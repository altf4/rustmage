mod support;

mod auto_tap_control;
mod auto_tap_matching;
mod auto_tap_named_followups;
mod auto_tap_payments;
mod auto_tap_search;
mod auto_tap_special;
mod auto_tap_spending;
mod bounded_choice_queries;
mod grouped_mana;
mod ordered_mana;
mod proposal_affordability;
mod spell_funding_permissions;

fn treasure() -> rustmage::Card {
    rustmage::Card::from_name("@token/b60f6cd3b44b22bd289fe4e2").unwrap()
}
