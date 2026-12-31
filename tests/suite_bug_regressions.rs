#[path = "support/iko.rs"]
mod shared;
mod support;

#[path = "bug_regressions/benchmark.rs"]
mod benchmark;
mod bfz_awaken_engine;
mod bfz_colorless_grant_engine;
mod bfz_converge_counters_engine;
mod bfz_equipped_blockers_engine;
mod bfz_prevention_engine;
mod bfz_sacrifice_subtypes_engine;
mod bug_hunt_activation_targets;
mod bug_hunt_airbend;
mod bug_hunt_archaic_draw;
mod bug_hunt_attached_target;
mod bug_hunt_attack_requirements;
mod bug_hunt_attacking_source;
mod bug_hunt_cage_former_controller;
mod bug_hunt_cleanup_aura;
mod bug_hunt_cleanup_delayed_trigger;
mod bug_hunt_conditional_creature_form;
mod bug_hunt_cornucopia_controller;
mod bug_hunt_crime_commit;
mod bug_hunt_delayed_attack_source;
mod bug_hunt_delayed_death;
mod bug_hunt_entry_life_replacement;
mod bug_hunt_equipment_apnap;
mod bug_hunt_exile_mana_funding;
mod bug_hunt_face_down_exile;
mod bug_hunt_graveyard_faces;
mod bug_hunt_kicker_targets;
mod bug_hunt_null_summoner_omen;
mod bug_hunt_omen_rest_in_peace;
mod bug_hunt_plot_costs;
mod bug_hunt_plot_faces;
mod bug_hunt_private_hand_selection;
mod bug_hunt_progenitus_prevention;
mod bug_hunt_resolution_harmonize;
mod bug_hunt_resolving_stack_target;
mod bug_hunt_shield_damage;
mod bug_hunt_simultaneous_damage;
mod bug_hunt_spell_departure;
mod bug_hunt_target_creature_form;
mod bug_hunt_teamwork;
mod bug_hunt_token_names;
mod bug_hunt_transform_copy;
mod bug_hunt_zone_controller;
mod bug_hunt_zone_replacement_order;
#[path = "bug_regressions/card_types.rs"]
mod card_types;
mod decision_forks;
mod decision_interruptions;
mod decision_payments;
#[path = "bug_regressions/departures.rs"]
mod departures;
#[path = "bug_regressions/outside_forks.rs"]
mod outside_forks;
#[path = "bug_regressions/search_concession.rs"]
mod search_concession;
#[path = "bug_regressions/static_abilities.rs"]
mod static_abilities;
