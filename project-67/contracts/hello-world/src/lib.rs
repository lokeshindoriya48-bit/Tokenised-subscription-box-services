#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Rental agreement structure
#[contracttype]
#[derive(Clone)]
pub struct RentalAgreement {
    pub rental_id: u64,
    pub equipment_name: String,
    pub owner: Address,
    pub renter: Address,
    pub daily_rate: i128,
    pub start_time: u64,
    pub end_time: u64,
    pub is_active: bool,
    pub is_completed: bool,
}

// Equipment listing structure
#[contracttype]
#[derive(Clone)]
pub struct Equipment {
    pub equip_id: u64,
    pub name: String,
    pub description: String,
    pub owner: Address,
    pub daily_rate: i128,
    pub is_available: bool,
}

// For tracking rental count
const RENTAL_COUNT: Symbol = symbol_short!("R_COUNT");
// For tracking equipment count
const EQUIP_COUNT: Symbol = symbol_short!("E_COUNT");

// Mapping equipment ID to Equipment struct
#[contracttype]
pub enum EquipmentBook {
    Equipment(u64),
}

// Mapping rental ID to RentalAgreement struct
#[contracttype]
pub enum RentalBook {
    Rental(u64),
}

#[contract]
pub struct MedicalRentalContract;

#[contractimpl]
impl MedicalRentalContract {
    // Function to list medical equipment for rent
    pub fn list_equipment(
        env: Env,
        owner: Address,
        name: String,
        description: String,
        daily_rate: i128,
    ) -> u64 {
        owner.require_auth();

        let mut equip_count: u64 = env.storage().instance().get(&EQUIP_COUNT).unwrap_or(0);
        equip_count += 1;

        let equipment = Equipment {
            equip_id: equip_count,
            name,
            description,
            owner,
            daily_rate,
            is_available: true,
        };

        env.storage()
            .instance()
            .set(&EquipmentBook::Equipment(equip_count), &equipment);
        env.storage().instance().set(&EQUIP_COUNT, &equip_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Equipment listed with ID: {}", equip_count);
        equip_count
    }

    // Function to create a rental agreement
    pub fn create_rental(env: Env, equip_id: u64, renter: Address, duration_days: u64) -> u64 {
        renter.require_auth();

        let mut equipment = Self::view_equipment(env.clone(), equip_id);

        if !equipment.is_available {
            panic!("Equipment is not available for rent");
        }

        let mut rental_count: u64 = env.storage().instance().get(&RENTAL_COUNT).unwrap_or(0);
        rental_count += 1;

        let start_time = env.ledger().timestamp();
        let end_time = start_time + (duration_days * 86400); // 86400 seconds per day

        let rental = RentalAgreement {
            rental_id: rental_count,
            equipment_name: equipment.name.clone(),
            owner: equipment.owner.clone(),
            renter: renter.clone(),
            daily_rate: equipment.daily_rate,
            start_time,
            end_time,
            is_active: true,
            is_completed: false,
        };

        equipment.is_available = false;

        env.storage()
            .instance()
            .set(&RentalBook::Rental(rental_count), &rental);
        env.storage()
            .instance()
            .set(&EquipmentBook::Equipment(equip_id), &equipment);
        env.storage().instance().set(&RENTAL_COUNT, &rental_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Rental agreement created with ID: {}", rental_count);
        rental_count
    }

    // Function to complete rental and make equipment available again
    pub fn complete_rental(env: Env, rental_id: u64, equip_id: u64) {
        let mut rental = Self::view_rental(env.clone(), rental_id);

        rental.renter.require_auth();

        if !rental.is_active {
            panic!("Rental is not active");
        }

        rental.is_active = false;
        rental.is_completed = true;

        let mut equipment = Self::view_equipment(env.clone(), equip_id);
        equipment.is_available = true;

        env.storage()
            .instance()
            .set(&RentalBook::Rental(rental_id), &rental);
        env.storage()
            .instance()
            .set(&EquipmentBook::Equipment(equip_id), &equipment);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Rental ID: {} completed successfully", rental_id);
    }

    // Function to view equipment details
    pub fn view_equipment(env: Env, equip_id: u64) -> Equipment {
        let key = EquipmentBook::Equipment(equip_id);

        env.storage().instance().get(&key).unwrap_or(Equipment {
            equip_id: 0,
            name: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            owner: Address::from_string(&String::from_str(
                &env,
                "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
            )),
            daily_rate: 0,
            is_available: false,
        })
    }

    // Function to view rental agreement details
    pub fn view_rental(env: Env, rental_id: u64) -> RentalAgreement {
        let key = RentalBook::Rental(rental_id);

        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(RentalAgreement {
                rental_id: 0,
                equipment_name: String::from_str(&env, "Not_Found"),
                owner: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                renter: Address::from_string(&String::from_str(
                    &env,
                    "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
                )),
                daily_rate: 0,
                start_time: 0,
                end_time: 0,
                is_active: false,
                is_completed: false,
            })
    }
}
