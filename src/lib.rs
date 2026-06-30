use uuid::Uuid;

#[derive(Debug)]
pub struct BudgetManager {
    budgets: Vec<Budget>,
}

impl BudgetManager {
    // Constructor to create a new empty BudgetManager instance
    pub fn new() -> Self {
        BudgetManager { 
            budgets: vec![] 
        }
    }

    // Add a new budget to the budget vector with UUID
    pub fn add(&mut self, name: String, budget: f64) {
        let id = Uuid::new_v4();
        let budget = Budget { 
            id: id, 
            name: name, 
            transactions: vec![], 
            budget: budget 
        };
        
        self.budgets.push(budget);
    }

    // Remove a budget from the budget vector by index
    pub fn remove(&mut self, index: usize) -> Option<Budget> {
        if index < self.budgets.len() {
            Some(self.budgets.remove(index))
        } else {
            None
        }
    }

    // Get a Budget instance at a specified index
    pub fn get(&self, index: usize) -> Option<&Budget> {
        self.budgets.get(index)
    }

    // Get a mutable Budget instance to modify
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Budget> {
        self.budgets.get_mut(index)
    }

    // Getter method to return a ref to the budgets vector
    pub fn list(&self) -> &Vec<Budget> {
        &self.budgets
    }
}

#[derive(Debug)]
pub struct Budget {
    id: Uuid,
    name: String,
    transactions: Vec<Transaction>,
    budget: f64,
}

impl Budget {
    // Add a new transaction to the transaction vector with UUID
    pub fn add(&mut self, amount: f64, description: String) {
        let id = Uuid::new_v4();
        let transaction = Transaction { 
            id: id, 
            amount: amount,
            description: description,
        };
        
        self.transactions.push(transaction);
    }

    // Remove a Transaction from the transaction vector by index
    pub fn remove(&mut self, index: usize) -> Option<Transaction> {
        if index < self.transactions.len() {
            Some(self.transactions.remove(index))
        } else {
            None
        }
    }

    // Get a Transaction instance at a specified index
    pub fn get(&self, index: usize) -> Option<&Transaction> {
        self.transactions.get(index)
    }

    // Getter method to access UUID
    pub fn id(&self) -> Uuid {
        self.id
    }

    // Get a mutable Transaction instance to modify
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Transaction> {
        self.transactions.get_mut(index)
    }

    // Getter method to return a ref to the transactions vector
    pub fn list(&self) -> &Vec<Transaction> {
        &self.transactions
    }

    // Getter method to access budget name
    pub fn name(&self) -> &String {
        &self.name
    }

    // Getter method to access budget budget
    pub fn budget(&self) -> &f64 {
        &self.budget
    }

    // Tracks budget amount spent for this budget
    pub fn spent(&self) -> f64 {
        self.transactions.iter().map(|t| t.amount()).sum()
    }

    // Calculates the remaining balance for this budget
    pub fn remaining(&self) -> f64 {
        self.budget - self.spent()
    }

    // Modify budget name
    pub fn edit_name(&mut self, name: String) {
        self.name = name;
    }

    // Modify budget budget
    pub fn edit_budget(&mut self, budget: f64) {
        self.budget = budget;
    }
}

#[derive(Debug)]
pub struct Transaction {
    id: Uuid,
    amount: f64,
    description: String,
}

impl Transaction {
    // Getter method to access UUID
    pub fn id(&self) -> Uuid {
        self.id
    }

    // Getter method to access transaction amount
    pub fn amount(&self) -> f64 {
        self.amount
    }

    // Getter method to access transaction description
    pub fn description(&self) -> &String {
        &self.description
    }

    // Modify transaction amount
    pub fn edit_amount(&mut self, amount: f64) {
        self.amount = amount;
    }

    // Modify transaction description
    pub fn edit_description(&mut self, description: String) {
        self.description = description;
    }
}
