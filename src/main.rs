use budget_manager::BudgetManager;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "budget_manager")]
#[command(about = "CLI for managing budgets")]
enum Commands {
    /// Add a new budget
    AddBudget {
        /// Name of the budget
        name: String,
        /// Total amount for the budget
        budget: f64,
    },

    /// Remove a budget
    RemoveBudget {
        /// Budget index to remove
        index: usize,
    },

    /// List all budgets
    ListBudgets,

    /// Edit a budget name
    EditBudgetName {
        /// Budget index
        index: usize,
        /// New name
        name: String,
    },

    /// Edit a budget total
    EditBudgetTotal {
        /// Budget index
        index: usize,
        /// New total
        total: f64,
    },

    /// Add a transaction to a budget
    AddTransaction {
        /// Budget index
        budget_index: usize,
        /// Transaction amount
        amount: f64,
        /// Transaction description
        description: String,
    },

    /// Remove a transaction
    RemoveTransaction {
        /// Budget index for the transaction to remove
        budget_index: usize,
        /// Transaction index to remove
        transaction_index: usize,
    },

    /// List transactions for a budget
    ListTransactions {
        /// Budget index
        budget_index: usize,
    },

    /// Edit a transaction amount
    EditTransactionAmount {
        /// Budget index
        budget_index: usize,
        /// Transaction index
        transaction_index: usize,
        /// New amount
        amount: f64,
    },

    /// Edit a transaction description
    EditTransactionDescription {
        /// Budget index
        budget_index: usize,
        /// Transaction index
        transaction_index: usize,
        /// New description
        description: String,
    }
}

fn main() {
    let command = Commands::parse();
    let mut manager = BudgetManager::new();

    match command {
        Commands::AddBudget { name, budget } => {
            manager.add(name, budget);
        }

        Commands::RemoveBudget { index } => {
            manager.remove(index);
        }

        Commands::ListBudgets => {
            if manager.list().is_empty() {
                eprintln!("No budgets found.")
            } else {
                for (i, budget) in manager.list().iter().enumerate() {
                    println!("[{}] {} - Budget: ${:.2}, Spent: ${:.2}, Remaining: ${:.2}",
                          i, budget.name(), budget.budget(), budget.spent(), budget.remaining());
                }
            }
        }

        Commands::EditBudgetName { index, name } => {
            if let Some(budget) = manager.get_mut(index) {
                budget.edit_name(name);
            } else {
                eprintln!("Error: Budget not found at index: {}", index);
            }
        }

        Commands::EditBudgetTotal { index, total } => {
            if let Some(budget) = manager.get_mut(index) {
                budget.edit_budget(total);
            }
        }

        Commands::AddTransaction { budget_index, amount, description } => {
            if let Some(budget) = manager.get_mut(budget_index) {
                budget.add(amount, description);
            } else {
                eprintln!("Error: Budget not found at index: {}", budget_index);
            }
        }

        Commands::RemoveTransaction { budget_index, transaction_index } => {
            if let Some(budget) = manager.get_mut(budget_index) {
                budget.remove(transaction_index);
            }
        }

        Commands::ListTransactions { budget_index } => {
            if let Some(budget) = manager.get(budget_index) {
                if budget.list().is_empty() {
                    eprintln!("No transactions found for budget: {}", budget.name());
                } else {
                   for (i, transaction) in budget.list().iter().enumerate() {
                        println!("[{}] Amount: ${:.2}, Description: {}",
                            i, transaction.amount(), transaction.description());
                    } 
                }
            }
        }

        Commands::EditTransactionAmount { budget_index, transaction_index, amount } => {
            if let Some(budget) = manager.get_mut(budget_index) {
                if let Some(transaction) = budget.get_mut(transaction_index) {
                    transaction.edit_amount(amount);
                } else {
                    eprintln!("Error: Transaction not found at index: {}", transaction_index);
                }
            }
        }

        Commands::EditTransactionDescription{ budget_index, transaction_index, description } => {
            if let Some(budget) = manager.get_mut(budget_index) {
                if let Some(transaction) = budget.get_mut(transaction_index) {
                    transaction.edit_description(description);
                } else {
                    eprintln!("Error: Transaction not found at index: {}", transaction_index);
                }
            }
        }
    }
}
