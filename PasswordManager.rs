mod man {

pub enum Locked {}
pub enum Unlocked {}

pub struct PasswordManager<State = Locked> {
    master_password: String,
    encryption: String,
    version: String,
    passwords: std::collections::HashMap<String, String>,
    state: std::marker::PhantomData<State>
}

impl PasswordManager<Locked> {
    pub fn unlock(self, inputed_password: String) -> Option<PasswordManager<Unlocked>> {
        if self.master_password == inputed_password {
            Some (PasswordManager {
            master_password: self.master_password,
            encryption: self.encryption,
            version: self.version,
            passwords: self.passwords,
            state: Default::default()
            })
        }
        else {
            None
        }
    }
}

impl PasswordManager<Unlocked> {
    pub fn lock(self) -> PasswordManager<Locked> {
        PasswordManager {
            master_password: self.master_password,
            encryption: self.encryption,
            version: self.version,
            passwords: self.passwords,
            state: Default::default()
        }
    }
    
    pub fn add_password(&mut self, field: String, password: String) {
        self.passwords.insert(field, password);
    }
    
    pub fn get_password(&self, field: &String) -> Option<&String> {
        self.passwords.get(field)
    }
    
    pub fn change_master_password(self, new_master_password: String) -> PasswordManager<Locked> {
        PasswordManager {
            master_password: new_master_password,
            encryption: self.encryption,
            version: self.version,
            passwords: self.passwords,
            state: Default::default()
        }
    }
}


impl<State> PasswordManager<State> {
    pub fn encryption(&self) -> String {
        self.encryption.clone()
    }
    pub fn version(&self) -> String {
        self.version.clone()
    }
}

impl PasswordManager {
    pub fn new(master_password: String, encryption: String, version: String) -> PasswordManager<Locked> {
        PasswordManager {
            master_password: master_password,
            encryption: encryption,
            version: version,
            passwords: Default::default(),
            state: Default::default()
        }
    }
}
}

fn main() {
    let mut manager : man::PasswordManager = man::PasswordManager::new("123".to_owned(), "STW".to_owned(), "1.0".to_owned());
    print!("{}\n", manager.version());
    let mut manager = manager.unlock("123".to_owned()).unwrap();

    manager.add_password("man".to_owned(), "1234".to_owned());
    let value = manager.get_password(&"man".to_owned()).unwrap();
    print!("{}\n", &value);
    
    let mut manager = manager.lock();
    let mut manager = manager.unlock("123".to_owned()).unwrap();
    let mut manager = manager.change_master_password("strong".to_owned());
    let mut manager = manager.unlock("strong".to_owned()).unwrap();
    let value2 = manager.get_password(&"man".to_owned()).unwrap();

}
