use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_attack(game: &mut Game, source: CardId) {
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(game);
    act(game, Action::Attack { card: source });
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, recipient: Option<CardId>) {
    act(game, activation(card, ability));
    if let Some(recipient) = recipient {
        target(game, recipient);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn matching_tokens(game: &Game, factory: Card, player: Player) -> usize {
    game.state
        .objects
        .iter()
        .filter(|object| {
            object.card == factory
                && object.is_token()
                && object.zone == Zone::Battlefield
                && object.controller == player
        })
        .count()
}

#[test]
fn aegis_angel_grants_indestructible_to_another_permanent_until_control_breaks() {
    let mut game = scenario(P);
    let idol = put(&mut game, P, "Mind Stone", Zone::Battlefield);
    let angel = put(&mut game, P, "Aegis Angel", Zone::Hand);
    cast(&mut game, angel, None);
    passes(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(angel),
        },
    );
    target(&mut game, idol);
    settle(&mut game);

    assert_eq!(stats(&game, angel), (5, 5));
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    assert!(game.keywords(idol).contains(Keywords::INDESTRUCTIBLE));
    game.change_controller(game.object_ref(angel), Q);
    assert!(!game.keywords(idol).contains(Keywords::INDESTRUCTIBLE));
    game.change_controller(game.object_ref(angel), P);
    assert!(!game.keywords(idol).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn archive_doubles_life_and_draws_after_the_first_draw_step_card() {
    let mut game = scenario(P);
    let archive = put(&mut game, P, "Alhammarret's Archive", Zone::Hand);
    let draw = put(&mut game, P, "Think Twice", Zone::Hand);
    let healing = put(&mut game, P, "Revitalize", Zone::Hand);
    cast(&mut game, archive, None);
    settle(&mut game);

    game.begin_step(Step::Upkeep);
    passes(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    game.state.players[P.index()].mana = [8; 6];
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 3);

    cast(&mut game, healing, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 26);
}

#[test]
fn angels_tomb_optionally_changes_its_exact_form_until_cleanup() {
    let mut game = scenario(P);
    let tomb = put(&mut game, P, "Angel's Tomb", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, tomb, None);
    settle(&mut game);
    cast(&mut game, bear, None);
    passes(&mut game);
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(tomb).kinds, ARTIFACT_KIND);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(tomb).kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(stats(&game, tomb), (3, 3));
    assert!(game.object_view(tomb).has_subtype("Angel"));
    assert_eq!(game.object_view(tomb).colors, colors::WHITE);
    assert!(game.keywords(tomb).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert_eq!(game.object_view(tomb).kinds, ARTIFACT_KIND);
}

#[test]
fn anointer_only_targets_an_attacker_and_grows_it() {
    let mut game = scenario(P);
    let anointer = put(&mut game, P, "Anointer of Champions", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, anointer), (1, 1));
    let activation = activation(anointer, 0);
    reject(&mut game, activation.clone());
    start_attack(&mut game, bear);
    act(&mut game, Action::FinishAttackers);
    act(&mut game, activation);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(anointer),
        },
    );
    target(&mut game, bear);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(anointer).tapped);
    assert_eq!(stats(&game, bear), (3, 3));
}

#[test]
fn avaricious_dragon_draws_on_own_draw_step_and_discards_at_own_end_step() {
    let mut game = scenario(P);
    let dragon = put(&mut game, P, "Avaricious Dragon", Zone::Hand);
    let held = put(&mut game, P, "Forest", Zone::Hand);
    cast(&mut game, dragon, None);
    settle(&mut game);
    assert_eq!(stats(&game, dragon), (4, 4));
    assert!(game.keywords(dragon).contains(Keywords::FLYING));

    game.begin_step(Step::Upkeep);
    passes(&mut game);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    game.begin_step(Step::End);
    game.prepare_triggers();
    passes(&mut game);
    while matches!(game.state.pending, Pending::EffectDiscard { .. }) {
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    }
    settle(&mut game);
    assert_eq!(game.hand_count(P), 0);
    assert_eq!(game.object_view(held).zone, Zone::Graveyard);
}

#[test]
fn blessed_spirits_counts_enchantment_casts_even_when_countered() {
    let mut game = scenario(P);
    let spirits = put(&mut game, P, "Blessed Spirits", Zone::Hand);
    let enchantment = put(&mut game, P, "Glorious Anthem", Zone::Hand);
    let cancel = put(&mut game, Q, "Cancel", Zone::Hand);
    cast(&mut game, spirits, None);
    settle(&mut game);
    assert_eq!(stats(&game, spirits), (2, 2));
    assert!(game.keywords(spirits).contains(Keywords::FLYING));

    cast(&mut game, enchantment, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(enchantment)));
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(spirits, CounterKind::PlusOne), 1);
}

#[test]
fn equipment_costs_and_layers_follow_its_exact_recipient_and_controller() {
    for (name, mana, bonus, trample) in [
        ("Brawler's Plate", 4, (2, 2), true),
        ("Helm of the Gods", 1, (1, 1), false),
    ] {
        let mut game = scenario(P);
        let equipment = put(&mut game, P, name, Zone::Battlefield);
        let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let opposing = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let enchantment = put(&mut game, P, "Phyrexian Arena", Zone::Battlefield);
        game.state.players[P.index()].mana = [0, 0, 0, 0, 0, mana - 1];
        reject(&mut game, activation(equipment, 0));
        game.state.players[P.index()].mana[5] += 1;
        act(&mut game, activation(equipment, 0));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(opposing),
            },
        );
        target(&mut game, bear);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, bear), (2 + bonus.0, 2 + bonus.1));
        assert_eq!(game.keywords(bear).contains(Keywords::TRAMPLE), trample);
        game.change_controller(game.object_ref(bear), Q);
        assert_eq!(stats(&game, bear), (2 + bonus.0, 2 + bonus.1));
        game.move_object(enchantment, Zone::Exile);
        assert_eq!(stats(&game, bear), if trample { (4, 4) } else { (2, 2) });
    }
}

#[test]
fn call_of_the_full_moon_checks_actual_spells_in_the_preceding_turn() {
    for spells in 1..=2 {
        let mut game = scenario(P);
        let aura = put(&mut game, P, "Call of the Full Moon", Zone::Hand);
        let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[bear as usize].summoning_sick = true;
        cast(&mut game, aura, Some(Target::Card(bear)));
        settle(&mut game);
        assert_eq!(stats(&game, bear), (5, 4));
        assert!(game.keywords(bear).contains(Keywords::TRAMPLE));
        if spells == 2 {
            let second = put(&mut game, P, "Ornithopter", Zone::Hand);
            cast(&mut game, second, None);
            settle(&mut game);
        }
        for _ in 0..30 {
            if game.state.active == Q
                && game.state.step == Step::Upkeep
                && game.state.pending == Pending::Priority
            {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
        assert_eq!(game.state.step, Step::Upkeep);
        assert_eq!(game.state.active, Q);
        settle(&mut game);
        assert_eq!(game.on_battlefield(aura), spells == 1);
    }
}

#[test]
fn clash_of_wills_uses_chosen_x_and_accepts_opposing_payment() {
    for paid in [false, true] {
        let mut game = scenario(Q);
        let opponent_spell = put(&mut game, Q, "Ornithopter", Zone::Hand);
        let counter = put(&mut game, P, "Clash of Wills", Zone::Hand);
        cast(&mut game, opponent_spell, None);
        game.state.players[Q.index()].mana = [0, 0, 0, 0, 0, if paid { 2 } else { 1 }];
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: counter });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(opponent_spell),
            },
        );
        act(&mut game, Action::ChooseX { value: 2 });
        pay(&mut game);
        passes(&mut game);
        if paid {
            assert_eq!(game.actor(), Some(Q));
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        } else if game
            .legal_actions()
            .contains(&Action::DeclineResolutionMana)
        {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(game.on_battlefield(opponent_spell), paid);
    }
}

#[test]
fn cruel_revival_resolves_both_target_groups_independently() {
    let mut game = scenario(P);
    let revival = put(&mut game, P, "Cruel Revival", Zone::Hand);
    let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let opposing_zombie = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let own_zombie = put(&mut game, P, "Walking Corpse", Zone::Graveyard);
    let opposing_grave = put(&mut game, Q, "Walking Corpse", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: revival });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing_zombie),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing_grave),
        },
    );
    target(&mut game, own_zombie);
    pay(&mut game);

    let mut lost_target = game.clone();
    lost_target.move_object(bear, Zone::Exile);
    settle(&mut lost_target);
    assert_eq!(lost_target.object_view(own_zombie).zone, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own_zombie).zone, Zone::Hand);
}

#[test]
fn six_renown_printings_mark_after_real_player_combat_damage() {
    for (name, base, keyword) in [
        ("Firefiend Elemental", (3, 2), Keywords::HASTE),
        ("Knight of the Pilgrim's Road", (3, 2), Keywords::NONE),
        ("Kytheon's Irregulars", (4, 3), Keywords::NONE),
        ("Stalwart Aven", (1, 3), Keywords::FLYING),
        ("Topan Freeblade", (2, 2), Keywords::VIGILANCE),
        ("War Oracle", (3, 3), Keywords::LIFELINK),
    ] {
        let mut game = scenario(P);
        let attacker = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, attacker, None);
        settle(&mut game);
        assert_eq!(stats(&game, attacker), base);
        assert!(game.keywords(attacker).contains(keyword));
        if keyword != Keywords::HASTE {
            game.state.objects[attacker as usize].summoning_sick = false;
        }
        start_attack(&mut game, attacker);
        act(&mut game, Action::FinishAttackers);
        assert_eq!(
            game.object_view(attacker).tapped,
            keyword != Keywords::VIGILANCE
        );
        passes(&mut game);
        act(&mut game, Action::FinishBlockers);
        passes(&mut game);
        settle(&mut game);
        assert!(game.object_view(attacker).renowned, "{name}");
        assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), 1);
        assert_eq!(stats(&game, attacker), (base.0 + 1, base.1 + 1));
        assert_eq!(game.state.players[Q.index()].life, 20 - base.0);
        assert_eq!(
            game.state.players[P.index()].life,
            20 + if keyword == Keywords::LIFELINK {
                base.0
            } else {
                0
            }
        );
    }
}

#[test]
fn kytheons_irregulars_pay_two_white_without_tapping_the_source() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Kytheon's Irregulars", Zone::Battlefield);
    let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 8];
    reject(&mut game, activation(source, 0));
    game.state.players[P.index()].mana[0] += 1;
    activate(&mut game, source, 0, Some(bear));
    settle(&mut game);
    assert!(!game.object_view(source).tapped);
    assert!(game.object_view(bear).tapped);
}

#[test]
fn foundry_sacrifices_during_payment_before_two_thopters_resolve() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Foundry of the Consuls", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut game, activation(land, 1));
    game.state.players[P.index()].mana[5] = 5;
    activate(&mut game, land, 1, None);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(matching_tokens(&game, Card::from_catalogue_id(5266), P), 0);
    settle(&mut game);
    assert_eq!(matching_tokens(&game, Card::from_catalogue_id(5266), P), 2);
}

#[test]
fn flying_creature_printings_expose_cost_stats_and_live_blocking() {
    for (name, expected, mana) in [
        ("Gold-Forged Sentinel", (4, 4), 6),
        ("Mahamoti Djinn", (5, 6), 6),
    ] {
        let mut game = scenario(P);
        let flyer = put(&mut game, P, name, Zone::Hand);
        let bear = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let spider = put(&mut game, Q, "Giant Spider", Zone::Battlefield);
        assert_eq!(Card::from_name(name).unwrap().fixed_mana_value(), mana);
        cast(&mut game, flyer, None);
        settle(&mut game);
        assert_eq!(stats(&game, flyer), expected);
        assert!(game.keywords(flyer).contains(Keywords::FLYING));
        game.state.objects[flyer as usize].summoning_sick = false;
        start_attack(&mut game, flyer);
        act(&mut game, Action::FinishAttackers);
        passes(&mut game);
        assert!(!game.legal_actions().iter().any(|action| matches!(action,
            Action::Block { blocker, .. } if *blocker == bear
        )));
        choose(&mut game, |action| {
            matches!(action,
                Action::Block { blocker, .. } if *blocker == spider
            )
        });
    }
}

#[test]
fn hangarback_pays_double_x_and_uses_only_its_last_plus_one_counters() {
    let mut game = scenario(P);
    let walker = put(&mut game, P, "Hangarback Walker", Zone::Hand);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut game, Action::AnnounceCast { card: walker });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, walker), (2, 2));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);

    game.state.objects[walker as usize].summoning_sick = false;
    game.state.players[P.index()].mana[5] = 1;
    activate(&mut game, walker, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::PlusOne), 3);
    game.add_counter(walker, CounterKind::Charge, 7);
    let mut exile = game.clone();
    exile.move_object(walker, Zone::Exile);
    exile.prepare_triggers();
    settle(&mut exile);
    assert_eq!(matching_tokens(&exile, Card::from_catalogue_id(5266), P), 0);

    game.move_object(walker, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(matching_tokens(&game, Card::from_catalogue_id(5266), P), 3);
}

#[test]
fn jayemdae_tome_uses_four_mana_and_tap_before_drawing() {
    let mut game = scenario(P);
    let tome = put(&mut game, P, "Jayemdae Tome", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut game, activation(tome, 0));
    game.state.players[P.index()].mana[5] += 1;
    activate(&mut game, tome, 0, None);
    assert!(game.object_view(tome).tapped);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[P.index()].mana[5], 0);
    reject(&mut game, activation(tome, 0));
}

#[test]
fn languish_affects_the_resolving_creature_cohort_for_both_players() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Languish", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(stats(&game, giant), (2, 2));
    assert!(game.on_battlefield(artifact));
    let late = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&game, late), (3, 3));
}

#[test]
fn mage_ring_network_combines_paid_storage_with_variable_immediate_mana() {
    let mut game = scenario(P);
    let land = put(&mut game, P, "Mage-Ring Network", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    activate(&mut game, land, 1, None);
    settle(&mut game);
    assert_eq!(game.counter_count(land, CounterKind::Storage), 1);
    assert_eq!(game.state.players[P.index()].mana[5], 0);
    game.state.objects[land as usize].tapped = false;
    game.add_counter(land, CounterKind::Storage, 2);
    let action = Action::ActivateMana {
        card: land,
        ability: 2,
        payment: [0; 6],
        counter_payment: Counters::of(CounterKind::Storage, 2),
        production: [0, 0, 0, 0, 0, 2],
    };
    assert!(game.state.stack.is_empty());
    act(&mut game, action);
    assert!(game.state.stack.is_empty());
    assert!(game.object_view(land).tapped);
    assert_eq!(game.counter_count(land, CounterKind::Storage), 1);
    assert_eq!(game.state.players[P.index()].mana[5], 2);
}

#[test]
fn mage_ring_responder_needs_paid_untap_and_shoots_the_defenders_creature() {
    let mut game = scenario(P);
    let responder = put(&mut game, P, "Mage-Ring Responder", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    game.state.objects[responder as usize].tapped = true;
    game.begin_turn();
    assert!(game.object_view(responder).tapped);
    game.begin_step(Step::Main1);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut game, activation(responder, 0));
    game.state.players[P.index()].mana[5] += 1;
    activate(&mut game, responder, 0, None);
    settle(&mut game);
    assert!(!game.object_view(responder).tapped);
    assert_eq!(stats(&game, responder), (7, 7));

    start_attack(&mut game, responder);
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn cullblade_counts_opposing_deaths_and_murder_investigation_uses_last_power() {
    let mut game = scenario(P);
    let aura = put(&mut game, P, "Murder Investigation", Zone::Hand);
    let cullblade = put(&mut game, Q, "Malakir Cullblade", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opponent_creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent_creature),
        },
    );
    target(&mut game, bear);
    pay(&mut game);
    settle(&mut game);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(bear)));
    settle(&mut game);
    game.move_object(opponent_creature, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, cullblade), (1, 1));

    game.move_object(bear, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, cullblade), (2, 2));
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(matching_tokens(&game, Card::from_catalogue_id(5318), P), 5);
}

#[test]
fn orbs_prevent_creature_damage_and_keep_its_controller_hexproof() {
    let mut game = scenario(Q);
    let orbs = put(&mut game, P, "Orbs of Warding", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let lightning = put(&mut game, Q, "Lightning Bolt", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: lightning });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    target(&mut game, ally);
    pay(&mut game);
    settle(&mut game);
    for source in [ally, enemy, lightning] {
        let amount = game.damage_source(source);
        game.apply_damage_batch(&[DamageEvent {
            source: amount,
            target: Target::Player(P),
            combat: false,
            preventable: true,
            amount: 2,
        }]);
        assert!(!game.advance_replacements(false));
    }
    assert_eq!(game.state.players[P.index()].life, 16);
    assert!(game.on_battlefield(orbs));
}

#[test]
fn prism_ring_names_one_public_color_and_triggers_only_for_its_owners_casts() {
    let mut game = scenario(P);
    let ring = put(&mut game, P, "Prism Ring", Zone::Hand);
    let red = put(&mut game, P, "Lightning Bolt", Zone::Hand);
    let green = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    cast(&mut game, ring, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Color(ChoiceColor::Red),
        },
    );
    for player in [P, Q] {
        let view = game
            .observe(player)
            .objects
            .into_iter()
            .find(|object| object.id == ring)
            .unwrap();
        assert_eq!(
            view.entry_choice,
            Some(EntryChoiceValue::Color(ChoiceColor::Red))
        );
    }
    cast(&mut game, green, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    cast(&mut game, red, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn ramroller_and_war_horn_use_other_artifacts_and_current_attackers() {
    let mut game = scenario(P);
    let ram = put(&mut game, P, "Ramroller", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, ram), (2, 3));
    put(&mut game, P, "War Horn", Zone::Battlefield);
    put(&mut game, P, "Mind Stone", Zone::Battlefield);
    assert_eq!(stats(&game, ram), (4, 3));

    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: ram });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(stats(&game, ram), (5, 3));
    assert_eq!(stats(&game, bear), (2, 2));
    assert_eq!(stats(&game, enemy), (2, 2));
}

#[test]
fn seismic_elemental_checks_flying_when_each_late_block_is_declared() {
    let mut game = scenario(P);
    let elemental = put(&mut game, P, "Seismic Elemental", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, elemental, None);
    settle(&mut game);
    assert_eq!(stats(&game, elemental), (4, 4));
    let spider = put(&mut game, Q, "Giant Spider", Zone::Battlefield);
    let flyer = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    start_attack(&mut game, bear);
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: spider,
            attacker: bear,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: flyer,
            attacker: bear,
        },
    );
}

#[test]
fn eternal_watch_taps_the_active_opponents_creature_before_attackers() {
    let mut game = scenario(Q);
    let sentinel = put(
        &mut game,
        P,
        "Sentinel of the Eternal Watch",
        Zone::Battlefield,
    );
    let friendly = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, sentinel), (4, 6));
    assert!(game.keywords(sentinel).contains(Keywords::VIGILANCE));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    target(&mut game, opponent);
    settle(&mut game);
    assert!(game.object_view(opponent).tapped);
    passes(&mut game);
    reject(&mut game, Action::Attack { card: opponent });
}

#[test]
fn sigil_of_valor_samples_live_others_and_keeps_the_original_attacker() {
    let mut game = scenario(P);
    let sigil = put(&mut game, P, "Sigil of Valor", Zone::Battlefield);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let bystander = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    activate(&mut game, sigil, 0, Some(attacker));
    settle(&mut game);
    start_attack(&mut game, attacker);
    let mut multiple = game.clone();
    act(&mut multiple, Action::Attack { card: bystander });
    act(&mut multiple, Action::FinishAttackers);
    settle(&mut multiple);
    assert_eq!(stats(&multiple, attacker), (2, 2));
    act(&mut game, Action::FinishAttackers);
    let late = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(sigil), game.object_ref(bystander)));
    settle(&mut game);
    game.move_object(late, Zone::Exile);
    assert_eq!(stats(&game, attacker), (4, 4));
    assert_eq!(stats(&game, bystander), (2, 2));
}

#[test]
fn smash_to_smithereens_damages_the_legal_artifacts_controller_even_if_it_survives() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Smash to Smithereens", Zone::Hand);
    let target_artifact = put(&mut game, Q, "Darksteel Citadel", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(target_artifact)));
    let mut missing = game.clone();
    missing.move_object(target_artifact, Zone::Exile);
    settle(&mut missing);
    assert_eq!(missing.state.players[Q.index()].life, 20);
    settle(&mut game);
    assert!(game.on_battlefield(target_artifact));
    assert_eq!(game.state.players[Q.index()].life, 17);
}

#[test]
fn sword_of_the_animist_offers_exact_tapped_basic_lands_on_attack() {
    let mut game = scenario(P);
    let sword = put(&mut game, P, "Sword of the Animist", Zone::Battlefield);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, P, "Mountain", Zone::Library);
    let nonbasic = put(&mut game, P, "Evolving Wilds", Zone::Library);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut game, sword, 0, Some(attacker));
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (3, 3));
    start_attack(&mut game, attacker);
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(land).zone, Zone::Library);

    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    act(&mut game, Action::ChooseSearch { card: land });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
}

#[test]
fn thopter_engineer_produces_an_artifact_flyer_and_grants_haste_to_artifact_creatures() {
    let mut game = scenario(P);
    let engineer = put(&mut game, P, "Thopter Engineer", Zone::Hand);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    cast(&mut game, engineer, None);
    settle(&mut game);
    let token = game
        .observe(P)
        .objects
        .into_iter()
        .find(|object| {
            object.card == Card::from_catalogue_id(5266) && object.zone == Zone::Battlefield
        })
        .unwrap();
    assert_eq!(stats(&game, engineer), (1, 3));
    assert_eq!(stats(&game, token.id), (1, 1));
    assert_eq!(token.kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(token.colors, 0);
    assert!(
        game.keywords(token.id)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert!(!game.keywords(bear).contains(Keywords::HASTE));
    assert!(!game.keywords(enemy).contains(Keywords::HASTE));
    game.move_object(engineer, Zone::Graveyard);
    assert!(!game.keywords(token.id).contains(Keywords::HASTE));
}

#[test]
fn thornbow_archer_checks_whether_its_opponent_controls_an_elf_at_resolution() {
    for controls_elf in [false, true] {
        let mut game = scenario(P);
        let archer = put(&mut game, P, "Thornbow Archer", Zone::Battlefield);
        put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let elf = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
        assert_eq!(stats(&game, archer), (1, 2));
        start_attack(&mut game, archer);
        act(&mut game, Action::FinishAttackers);
        if !controls_elf {
            game.move_object(elf, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[Q.index()].life,
            if controls_elf { 20 } else { 19 }
        );
    }
}

#[test]
fn throwing_knife_targets_before_resolution_then_pays_with_the_original_equipment() {
    let mut game = scenario(P);
    let knife = put(&mut game, P, "Throwing Knife", Zone::Battlefield);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    activate(&mut game, knife, 0, Some(attacker));
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (4, 2));
    start_attack(&mut game, attacker);
    act(&mut game, Action::FinishAttackers);
    target(&mut game, victim);
    passes(&mut game);
    let mut declined = game.clone();
    if declined
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::ChooseOptional { .. }))
    {
        act(&mut declined, Action::ChooseOptional { accept: false });
    } else {
        choose(&mut declined, |action| {
            matches!(action, Action::DeclineEffectPayment)
        });
    }
    settle(&mut declined);
    assert!(declined.on_battlefield(victim) && declined.on_battlefield(knife));

    if game
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::ChooseOptional { .. }))
    {
        act(&mut game, Action::ChooseOptional { accept: true });
    }
    if game.state.pending != Pending::Priority {
        choose(
            &mut game,
            |action| matches!(action, Action::ChooseEffectObject { object } if object.card == knife),
        );
    }
    settle(&mut game);
    assert_eq!(
        (game.object_view(knife).zone, game.object_view(victim).zone),
        (Zone::Graveyard, Zone::Graveyard)
    );
    assert_eq!(stats(&game, attacker), (2, 2));
}
