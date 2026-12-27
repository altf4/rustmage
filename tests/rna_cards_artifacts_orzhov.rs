use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(game: &mut Game, source: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn automaton_and_guildpact_use_current_controller_and_effective_characteristics() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let automaton = put(&mut game, player, "Dovin's Automaton", Zone::Battlefield);
    let glass = put(
        &mut game,
        player,
        "Glass of the Guildpact",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Dreadhorde Butcher", Zone::Battlefield);
    let enemy = put(&mut game, other, "Dreadhorde Butcher", Zone::Battlefield);
    let foreign_dovin = put(
        &mut game,
        other,
        "Dovin, Hand of Control",
        Zone::Battlefield,
    );
    game.add_counter(foreign_dovin, CounterKind::Loyalty, 5);
    assert_eq!(
        game.stats(automaton),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert!(!game.keywords(automaton).contains(Keywords::VIGILANCE));
    let dovin = put(
        &mut game,
        player,
        "Dovin, Hand of Control",
        Zone::Battlefield,
    );
    game.add_counter(dovin, CounterKind::Loyalty, 5);
    assert_eq!(
        game.stats(automaton),
        Stats {
            power: 5,
            toughness: 5
        }
    );
    assert!(game.keywords(automaton).contains(Keywords::VIGILANCE));
    assert_eq!(
        game.stats(ally),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        game.stats(enemy),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    game.move_object(dovin, Zone::Graveyard);
    game.move_object(glass, Zone::Graveyard);
    assert_eq!(game.stats(automaton).power, 3);
    assert!(!game.keywords(automaton).contains(Keywords::VIGILANCE));
    assert_eq!(game.stats(ally).power, 1);
}

#[test]
fn plaza_rechecks_two_current_gates_and_reflects_their_actual_mana_types() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let gate = put(&mut game, player, "Azorius Guildgate", Zone::Battlefield);
    put(&mut game, player, "Rakdos Guildgate", Zone::Battlefield);
    put(&mut game, other, "Simic Guildgate", Zone::Battlefield);
    let plaza = put(&mut game, player, "Plaza of Harmony", Zone::Hand);
    act(&mut game, Action::PlayLand { card: plaza });
    let mut lost_gate = game.clone();
    lost_gate.move_object(gate, Zone::Graveyard);
    settle(&mut lost_gate);
    assert_eq!(lost_gate.state.players[player.index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(!game.object_view(plaza).tapped);
    let mut production = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ActivateMana {
                card, production, ..
            } if card == plaza => Some(production),
            _ => None,
        })
        .collect::<Vec<_>>();
    production.sort_unstable();
    assert_eq!(
        production,
        vec![
            [0, 0, 0, 0, 0, 1],
            [0, 0, 0, 1, 0, 0],
            [0, 0, 1, 0, 0, 0],
            [0, 1, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0],
        ]
    );
}

#[test]
fn junktroller_and_claws_keep_graveyard_choices_exact_and_draw_independently() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let junk = put(&mut game, player, "Junktroller", Zone::Battlefield);
    let claws = put(&mut game, player, "Scrabbling Claws", Zone::Battlefield);
    let buried = put(&mut game, other, "Bear Cub", Zone::Graveyard);
    let chosen = put(&mut game, other, "Forest", Zone::Graveyard);
    let other_option = put(&mut game, other, "Island", Zone::Graveyard);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);

    assert!(game.keywords(junk).contains(Keywords::DEFENDER));
    assert_eq!(
        game.stats(junk),
        Stats {
            power: 0,
            toughness: 6
        }
    );
    activate(&mut game, junk, 0, Some(Target::Card(buried)));
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Library);
    assert_eq!(
        game.state.players[other.index()].library.first(),
        Some(&buried)
    );

    activate(&mut game, claws, 0, Some(Target::Player(other)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(other));
    let exile = Action::Sacrifice {
        object: game.object_ref(chosen),
    };
    assert!(!game.legal_actions().contains(&Action::Sacrifice {
        object: game.object_ref(own)
    }));
    act(&mut game, exile);
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Exile);
    assert_eq!(game.object_view(other_option).zone, Zone::Graveyard);
    let start = game.library_card_count(player);
    activate(&mut game, claws, 1, Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(claws).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Exile);
    assert_eq!(game.library_card_count(player), start - 1);
}

#[test]
fn screaming_shield_grants_the_bear_the_tap_cost_and_tome_observes_cast_colors() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let equipped = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let shield = put(&mut game, player, "Screaming Shield", Zone::Battlefield);
    let tome = put(
        &mut game,
        player,
        "Tome of the Guildpact",
        Zone::Battlefield,
    );

    let grant = Action::AnnounceAttachedAbility {
        grantor: game.object_ref(shield),
        ability: 0,
    };
    assert!(!game.legal_actions().contains(&grant));
    activate(&mut game, shield, 1, Some(Target::Card(equipped)));
    settle(&mut game);
    assert_eq!(
        game.stats(equipped),
        Stats {
            power: 2,
            toughness: 5
        }
    );
    let start = game.library_card_count(other);
    act(&mut game, grant);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(other),
        },
    );
    pay(&mut game);
    assert!(game.object_view(equipped).tapped);
    assert!(!game.object_view(shield).tapped);
    game.move_object(shield, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.library_card_count(other), start - 3);

    let start = game.library_card_count(player);
    let spell = put(&mut game, player, "Mortify", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(enemy)));
    settle(&mut game);
    assert_eq!(game.library_card_count(player), start - 1);
    let opt = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, opt, Some(Target::Player(other)));
    settle(&mut game);
    assert_eq!(game.library_card_count(player), start - 1);
    assert!(game.legal_actions().iter().any(|action| matches!(action,
        Action::ActivateMana { card, production, .. } if *card == tome && *production == [0, 0, 0, 1, 0, 0]
    )));
}

#[test]
fn rna_factories_preserve_characteristics_and_domri_emblem_creates_a_beast_on_either_end_step() {
    let player = Player::P0;
    let other = player.other();
    for turn_player in [player, other] {
        let mut game = scenario(turn_player);
        game.create_emblem(player, Card::from_catalogue_id(11426));
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        let beast = game
            .state
            .objects
            .iter()
            .position(|object| {
                object.zone == Zone::Battlefield && object.card == Card::from_catalogue_id(11424)
            })
            .unwrap() as CardId;
        assert_eq!(game.object_view(beast).controller, player);
        assert_eq!(game.object_view(beast).colors, 24);
        assert_eq!(
            game.stats(beast),
            Stats {
                power: 4,
                toughness: 4
            }
        );
        assert!(game.keywords(beast).contains(Keywords::TRAMPLE));
    }
    let mut game = scenario(player);
    for (factory, (power, toughness), keyword) in [
        (11420, (0, 2), Keywords::NONE),
        (11421, (3, 3), Keywords::NONE),
        (11422, (3, 3), Keywords::NONE),
        (11423, (2, 2), Keywords::NONE),
        (11425, (4, 4), Keywords::FLYING.union(Keywords::VIGILANCE)),
    ] {
        let token = spawn(
            &mut game,
            player,
            Card::from_catalogue_id(factory),
            Zone::Battlefield,
        );
        assert_eq!(game.stats(token), Stats { power, toughness });
        assert_eq!(game.keywords(token), keyword);
    }
}

#[test]
fn the_benthid_illusion_prevents_its_exact_attacker_from_untapping_once() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    let attacker = put(&mut game, other, "Bear Cub", Zone::Battlefield);
    let illusion = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(11420),
        Zone::Battlefield,
    );
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..4 {
        if game.state.pending == Pending::Blockers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::Block {
            blocker: illusion,
            attacker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert!(!game.untap_active_player());
    assert!(game.object_view(attacker).tapped);
    game.state.active = player;
    game.state.turn += 1;
    assert!(!game.untap_active_player());
    game.state.active = other;
    game.state.turn += 1;
    assert!(!game.untap_active_player());
    assert!(!game.object_view(attacker).tapped);
}

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SPIRIT: Card = Card::from_catalogue_id(5477);

fn spirit_count(game: &Game, controller: Player) -> usize {
    game.state
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == controller
                && object.card == SPIRIT
        })
        .count()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn resolve_triggers(game: &mut Game) {
    for _ in 0..24 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("RNA trigger sequence did not settle");
}

#[test]
fn bell_haunt_orders_the_discard_and_life_gain_and_thrull_drains_independently() {
    for opposing_hand in [false, true] {
        let mut game = scenario(P);
        let bell = put(&mut game, P, "Basilica Bell-Haunt", Zone::Hand);
        let thrull = put(&mut game, P, "Grasping Thrull", Zone::Hand);
        let hand = opposing_hand.then(|| put(&mut game, Q, "Bear Cub", Zone::Hand));
        cast(&mut game, bell, None);
        pass_pair(&mut game);
        if let Some(card) = hand {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(Q));
            assert_eq!(game.state.players[0].life, 20);
            act(&mut game, Action::Discard { card });
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!(game.state.players[0].life, 23);
        cast(&mut game, thrull, None);
        settle(&mut game);
        assert_eq!(
            (game.state.players[0].life, game.state.players[1].life),
            (25, 18)
        );
        assert!(game.keywords(thrull).contains(Keywords::FLYING));
    }
}

#[test]
fn vizkopa_vampire_casts_with_either_hybrid_color_and_gains_life_in_combat() {
    for mana in [[1, 0, 0, 0, 0, 2], [0, 0, 1, 0, 0, 2]] {
        let mut game = scenario(P);
        game.state.players[0].mana = mana;
        let vampire = put(&mut game, P, "Vizkopa Vampire", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: vampire });
        if game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ChooseSpellCost { .. }))
        {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        pay(&mut game);
        settle(&mut game);
        assert!(game.keywords(vampire).contains(Keywords::LIFELINK));
        game.state.objects[vampire as usize].summoning_sick = false;
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: vampire });
        act(&mut game, Action::FinishAttackers);
        for _ in 0..12 {
            if game.state.players[1].life < 20 {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::FinishBlockers)
            });
        }
        assert_eq!(
            (game.state.players[0].life, game.state.players[1].life),
            (23, 17)
        );
    }
}

#[test]
fn teysa_doubles_afterlife_and_grants_keywords_only_to_her_controllers_tokens() {
    let mut game = scenario(P);
    put(&mut game, P, "Teysa Karlov", Zone::Battlefield);
    let seraph = put(&mut game, P, "Seraph of the Scales", Zone::Battlefield);
    let oligarch = put(&mut game, P, "Imperious Oligarch", Zone::Battlefield);
    let murder = put(&mut game, P, "Murder", Zone::Hand);
    let second = put(&mut game, P, "Murder", Zone::Hand);
    let foreign_spirit = spawn(&mut game, Q, SPIRIT, Zone::Battlefield);

    assert!(game.keywords(oligarch).contains(Keywords::VIGILANCE));
    assert_eq!(game.keywords(foreign_spirit), Keywords::FLYING);
    activate(&mut game, seraph, 0, None);
    settle(&mut game);
    assert!(game.keywords(seraph).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(seraph).contains(Keywords::DEATHTOUCH));
    activate(&mut game, seraph, 1, None);
    settle(&mut game);
    assert!(game.keywords(seraph).contains(Keywords::DEATHTOUCH));

    cast(&mut game, murder, Some(Target::Card(oligarch)));
    resolve_triggers(&mut game);
    assert_eq!(spirit_count(&game, P), 2);
    cast(&mut game, second, Some(Target::Card(seraph)));
    resolve_triggers(&mut game);
    assert_eq!(spirit_count(&game, P), 6);
    for owned in game.controlled_token_ids(P) {
        assert_eq!(
            game.keywords(owned),
            Keywords::FLYING
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK)
        );
        assert_eq!(game.object_view(owned).colors, 5);
    }
}

#[test]
fn knight_and_pontiff_charge_distinct_sacrifices_and_knight_supplies_afterlife_three() {
    let mut game = scenario(P);
    let knight = put(&mut game, P, "Knight of the Last Breath", Zone::Battlefield);
    let pontiff = put(&mut game, P, "Pitiless Pontiff", Zone::Battlefield);
    let nontoken = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let token = spawn(&mut game, P, SPIRIT, Zone::Battlefield);
    let announce = |game: &mut Game, card| {
        act(
            game,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        )
    };
    let sacrifice = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    announce(&mut game, knight);
    let itself = sacrifice(&game, knight);
    let rejected_token = sacrifice(&game, token);
    reject(&mut game, itself);
    reject(&mut game, rejected_token);
    let other = sacrifice(&game, nontoken);
    act(&mut game, other);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(spirit_count(&game, P), 2);

    announce(&mut game, pontiff);
    let itself = sacrifice(&game, pontiff);
    reject(&mut game, itself);
    let payable = sacrifice(&game, token);
    act(&mut game, payable);
    pay(&mut game);
    settle(&mut game);
    let granted = Keywords::DEATHTOUCH.union(Keywords::INDESTRUCTIBLE);
    assert!(game.keywords(pontiff).contains(granted));

    let murder = put(&mut game, P, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(knight)));
    resolve_triggers(&mut game);
    assert_eq!(spirit_count(&game, P), 4);
    game.finish_cleanup();
    assert!(!game.keywords(pontiff).intersects(granted));
}

#[test]
fn ethereal_absolution_modifies_both_battlefields_and_checks_the_exact_exile_receipt() {
    let mut game = scenario(P);
    let curse = put(&mut game, P, "Ethereal Absolution", Zone::Battlefield);
    let ally = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let friendly_grave = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, Q, "Shock", Zone::Graveyard);
    let enemy_grave = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    assert_eq!(
        game.stats(ally),
        Stats {
            power: 3,
            toughness: 3
        }
    );
    assert_eq!(
        game.stats(enemy),
        Stats {
            power: 1,
            toughness: 1
        }
    );
    let illegal = Action::ChooseTarget {
        target: Target::Card(friendly_grave),
    };
    act(
        &mut game,
        Action::AnnounceActivate {
            card: curse,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut game, illegal);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(spirit_count(&game, P), 0);

    activate(&mut game, curse, 0, Some(Target::Card(enemy_grave)));
    settle(&mut game);
    assert_eq!(game.object_view(enemy_grave).zone, Zone::Exile);
    assert_eq!(spirit_count(&game, P), 1);
}

fn select_clause(game: &mut Game, kind: CastCostClause) {
    let clause = game
        .observe(P)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|cost| cost.clause == kind && !cost.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn final_payment_accepts_either_cost_and_destroys_the_bound_target() {
    let mut game = scenario(P);
    let payment = put(&mut game, P, "Final Payment", Zone::Hand);
    let enchantment = put(&mut game, P, "Glorious Anthem", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: payment });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    select_clause(&mut game, CastCostClause::Additional);
    let sacrifice = Action::ChooseAdditionalCost {
        object: game.object_ref(enchantment),
    };
    for pay_life in [false, true] {
        let mut branch = game.clone();
        act(
            &mut branch,
            if pay_life {
                Action::ChooseAdditionalLife
            } else {
                sacrifice.clone()
            },
        );
        select_clause(&mut branch, CastCostClause::Mana);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(branch.state.players[0].life, if pay_life { 15 } else { 20 });
        assert_eq!(
            branch.object_view(enchantment).zone,
            if pay_life {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn kaya_s_wrath_gains_life_only_for_actual_destructions_under_its_caster() {
    let mut game = scenario(P);
    let controlled = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.state.objects[controlled as usize].controller = P;
    let foreign = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[foreign as usize].controller = Q;
    let survivor = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    game.state.objects[survivor as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let spell = put(&mut game, P, "Kaya's Wrath", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(controlled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(game.state.players[0].life, 21);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn kaya_orzhov_usurper_uses_same_graveyard_permanent_threshold_and_exiled_ownership() {
    let mut game = scenario(P);
    let kaya = put(&mut game, P, "Kaya, Orzhov Usurper", Zone::Hand);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut game, Q, "Shock", Zone::Graveyard);
    let friendly = put(&mut game, P, "Shock", Zone::Graveyard);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    let cheap = put(&mut game, Q, "Springleaf Drum", Zone::Battlefield);
    cast(&mut game, kaya, None);
    settle(&mut game);
    assert_eq!(game.counter_count(kaya, CounterKind::Loyalty), 3);
    let mut plus = game.clone();
    announce_activation(&mut plus, kaya, 0);
    act(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    reject(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    act(
        &mut plus,
        Action::ChooseTarget {
            target: Target::Card(spell),
        },
    );
    if plus.legal_actions().contains(&Action::FinishTargets) {
        act(&mut plus, Action::FinishTargets);
    }
    if matches!(plus.state.pending, Pending::PayCosts { .. }) {
        pay(&mut plus);
    }
    settle(&mut plus);
    assert_eq!(plus.object_view(creature).zone, Zone::Exile);
    assert_eq!(plus.object_view(spell).zone, Zone::Exile);
    assert_eq!(plus.state.players[0].life, 22);
    assert_eq!(plus.counter_count(kaya, CounterKind::Loyalty), 4);

    let mut minus = game.clone();
    announce_activation(&mut minus, kaya, 1);
    reject(
        &mut minus,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut minus,
        Action::ChooseTarget {
            target: Target::Card(cheap),
        },
    );
    if matches!(minus.state.pending, Pending::PayCosts { .. }) {
        pay(&mut minus);
    }
    settle(&mut minus);
    assert_eq!(minus.object_view(cheap).zone, Zone::Exile);

    game.move_object(creature, Zone::Exile);
    game.move_object(spell, Zone::Exile);
    game.move_object(friendly, Zone::Exile);
    game.add_counter(kaya, CounterKind::Loyalty, 2);
    activate(&mut game, kaya, 2, Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (22, 18)
    );
}

fn split(game: &mut Game, source: CardId, half: SplitHalf, target: Target) {
    act(
        game,
        Action::AnnounceSplit {
            card: source,
            half,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    act(game, Action::ChooseTarget { target });
    pay(game);
}

#[test]
fn consecrate_and_consume_choose_independent_draw_and_greatest_power_routes() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Consecrate // Consume", Zone::Hand);
    let corpse = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
    let large = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let equal = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let small = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let mut consecrate = game.clone();
    split(&mut consecrate, card, SplitHalf::Left, Target::Card(corpse));
    settle(&mut consecrate);
    assert_eq!(consecrate.object_view(card).zone, Zone::Graveyard);
    assert_eq!(consecrate.object_view(corpse).zone, Zone::Exile);
    assert_eq!(consecrate.state.players[0].cards_drawn_this_turn, 1);

    split(&mut game, card, SplitHalf::Right, Target::Player(Q));
    pass_pair(&mut game);
    let small = Action::Sacrifice {
        object: game.object_ref(small),
    };
    reject(&mut game, small);
    let large = Action::Sacrifice {
        object: game.object_ref(large),
    };
    act(&mut game, large);
    assert_eq!(game.state.players[0].life, 23);
    assert_eq!(game.object_view(equal).zone, Zone::Battlefield);
}

#[test]
fn revival_and_revenge_distinguish_owned_small_creatures_and_odd_life_totals() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Revival // Revenge", Zone::Hand);
    let corpse = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let mut revival = game.clone();
    split(&mut revival, card, SplitHalf::Left, Target::Card(corpse));
    settle(&mut revival);
    assert_eq!(revival.object_view(corpse).zone, Zone::Battlefield);
    game.state.players[0].life = 7;
    game.state.players[1].life = 15;
    split(&mut game, card, SplitHalf::Right, Target::Player(Q));
    settle(&mut game);
    assert_eq!(
        (game.state.players[0].life, game.state.players[1].life),
        (14, 7)
    );
}

#[test]
fn locket_and_guildmage_use_exact_mana_options_and_target_categories() {
    let mut game = scenario(P);
    let locket = put(&mut game, P, "Orzhov Locket", Zone::Battlefield);
    for color in [0, 2] {
        let mut production = [0; 6];
        production[color] = 1;
        assert!(game.legal_actions().iter().any(|action| matches!(action,
            Action::ActivateMana { card, production: actual, .. }
                if *card == locket && *actual == production
        )));
    }
    game.state.players[0].mana = [2, 0, 2, 0, 0, 0];
    announce_activation(&mut game, locket, 1);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseActivationCost { .. })
    });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(locket).zone, Zone::Graveyard);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 2);

    game.state.players[0].mana = [8; 6];
    let guildmage = put(&mut game, P, "Syndicate Guildmage", Zone::Battlefield);
    let large = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let small = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    game.add_counter(large, CounterKind::PlusOne, 1);
    announce_activation(&mut game, guildmage, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(large).tapped);
    assert!(game.object_view(guildmage).tapped);

    game.untap_objects(&[guildmage], untap_rules::UntapCause::Effect);
    announce_activation(&mut game, guildmage, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[1].life, 18);
}

#[test]
fn gate_reprints_use_the_current_controller_for_their_joint_rules() {
    let mut game = scenario(P);
    let colossus = put(&mut game, P, "Gate Colossus", Zone::Graveyard);
    let sneak = put(&mut game, P, "Gateway Sneak", Zone::Battlefield);
    let angel = put(&mut game, P, "Archway Angel", Zone::Hand);
    let gate = put(&mut game, P, "Azorius Guildgate", Zone::Hand);
    put(&mut game, Q, "Rakdos Guildgate", Zone::Battlefield);
    let small = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, Q, "Hill Giant", Zone::Battlefield);

    act(&mut game, Action::PlayLand { card: gate });
    for _ in 0..16 {
        if game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending == Pending::Priority
        {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::ChooseOptional { accept: true }
            )
        });
    }
    assert_eq!(game.top_library_card(P), Some(colossus));
    assert!(game.keywords(sneak).contains(Keywords::CANT_BE_BLOCKED));
    cast(&mut game, angel, None);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 22);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: sneak });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..18 {
        if game.hand_count(P) == 1 {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::FinishBlockers)
        });
    }
    assert_eq!(game.state.players[1].life, 19);
    assert_eq!(game.object_view(colossus).zone, Zone::Hand);

    game.state.step = Step::Main2;
    game.state.priority = P;
    game.state.players[0].mana = [0, 0, 0, 0, 0, 7];
    let mut without_gate = game.clone();
    without_gate.move_object(gate, Zone::Graveyard);
    reject(&mut without_gate, Action::AnnounceCast { card: colossus });
    cast(&mut game, colossus, None);
    settle(&mut game);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    assert!(!game.can_block_pair(small, colossus));
    assert!(game.can_block_pair(large, colossus));
}

#[test]
fn azorius_printings_reuse_their_canonical_rules_including_land_entry_and_mana() {
    for (name, identity) in [
        ("Archway Angel", 217),
        ("Azorius Guildgate", 295),
        ("Concordia Pegasus", 9612),
        ("Essence Capture", 7566),
        ("Gate Colossus", 1694),
        ("Gateway Sneak", 1696),
        ("Haazda Officer", 10758),
        ("Hallowed Fountain", 1931),
        ("Impassioned Orator", 10768),
        ("Island", 1),
        ("Plains", 0),
        ("Prowling Caracal", 10824),
    ] {
        assert_eq!(
            Card::from_name(name),
            Some(Card::from_catalogue_id(identity)),
            "{name}"
        );
    }

    for (name, color) in [("Plains", 0), ("Island", 1)] {
        let mut game = scenario(P);
        game.state.players[0].mana = [0; 6];
        let land = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        act(&mut game, Action::TapMana { card: land });
        let mut expected = [0; 6];
        expected[color] = 1;
        assert_eq!(game.state.players[0].mana, expected);
    }
    for name in ["Azorius Guildgate", "Hallowed Fountain"] {
        let mut game = scenario(P);
        let land = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        if name == "Hallowed Fountain" {
            let mut declined = game.clone();
            act(&mut declined, Action::ChooseEntryLife { pay: false });
            assert!(declined.object_view(land).tapped);
            act(&mut game, Action::ChooseEntryLife { pay: true });
            assert!(!game.object_view(land).tapped);
            assert_eq!(game.state.players[0].life, 18);
        } else {
            assert!(game.object_view(land).tapped);
            game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        }
        for index in 0..2 {
            let mut branch = game.clone();
            branch.state.players[0].mana = [0; 6];
            let mut expected = [0; 6];
            expected[index] = 1;
            choose(&mut branch, |action| match action {
                Action::TapMana { card } => {
                    *card == land && name == "Hallowed Fountain" && index == 0
                }
                Action::TapGrantedMana {
                    card, production, ..
                }
                | Action::ActivateMana {
                    card, production, ..
                } => *card == land && *production == expected,
                _ => false,
            });
            assert_eq!(branch.state.players[0].mana, expected);
        }
    }
}
