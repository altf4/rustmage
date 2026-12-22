use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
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

fn activate(game: &mut Game, card: CardId, ability: u16, chosen: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(chosen) = chosen {
        target(game, chosen);
    } else if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn one_multicolor_foundations_glissa_combat_modes_each_resolve() {
    let p = Player::P0;
    for mode in [0, 1, 2] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Glissa Sunslayer", Zone::Battlefield);
        let enchantment = put(&mut game, p.other(), "Phyrexian Arena", Zone::Battlefield);
        let permanent = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
        game.add_counter(permanent, CounterKind::Oil, 2);
        game.add_counter(permanent, CounterKind::Charge, 2);
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::DEATHTOUCH.union(Keywords::FIRST_STRIKE))
        );
        attack(&mut game, source);
        passes(&mut game);
        act(&mut game, Action::FinishBlockers);
        for _ in 0..10 {
            if game.legal_actions().contains(&Action::ChooseMode { mode }) {
                break;
            }
            act(&mut game, Action::Pass);
        }
        act(&mut game, Action::ChooseMode { mode });
        if mode != 0 {
            target(&mut game, if mode == 1 { enchantment } else { permanent });
        }
        passes(&mut game);
        match mode {
            0 => {
                assert_eq!(game.state.players[p.index()].life, 19);
                assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
            }
            1 => assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard),
            _ => {
                for counter in [CounterKind::Oil, CounterKind::Charge, CounterKind::Oil] {
                    act(&mut game, Action::SelectTargetCounter { counter });
                }
                if game
                    .legal_actions()
                    .contains(&Action::FinishTargetCounterRemoval)
                {
                    reject(
                        &mut game,
                        Action::SelectTargetCounter {
                            counter: CounterKind::Charge,
                        },
                    );
                    act(&mut game, Action::FinishTargetCounterRemoval);
                }
                assert_eq!(game.counter_count(permanent, CounterKind::Oil), 0);
                assert_eq!(game.counter_count(permanent, CounterKind::Charge), 1);
            }
        }
    }
}

#[test]
fn tyvar_permits_a_new_elf_to_pay_for_a_spell_but_not_attack() {
    let p = Player::P1;
    let mut g = scenario(p);
    let tyvar = put(&mut g, p, "Tyvar, Jubilant Brawler", Zone::Hand);
    cast(&mut g, tyvar, None);
    settle(&mut g);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    cast(&mut g, elf, None);
    settle(&mut g);
    assert!(g.object_view(elf).summoning_sick);
    assert!(!g.keywords(elf).contains(Keywords::HASTE));
    let mut combat = g.clone();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    reject(&mut combat, Action::Attack { card: elf });
    g.state.players[p.index()].mana = [0; 6];
    let card = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    let cast = Action::AnnounceCast { card };
    let mut without = g.clone();
    without.move_object(tyvar, Zone::Graveyard);
    reject(&mut without, cast.clone());
    assert!(g.legal_actions().contains(&cast));
    act(&mut g, cast);
    let tap = Action::TapMana { card: elf };
    assert!(g.legal_actions().contains(&tap));
    let before = g.snapshot();
    let view = g.observe(p);
    let id = view.attempt.unwrap().attempt_id;
    let plan = g
        .plan_mana_payment(p, g.revision(), id, &AutoTapOptions::default())
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed);
    assert_eq!(plan.actions.first(), Some(&tap));
    assert_eq!(g.snapshot(), before);
    let mut manual = g.clone();
    act(&mut manual, tap);
    pay(&mut manual);
    let result = g
        .auto_pay_mana_with_limit(p, g.revision(), id, &AutoTapOptions::default(), 2)
        .unwrap();
    assert_eq!(result.actions, plan.actions);
    assert_eq!(manual.snapshot(), g.snapshot());
}

#[test]
fn one_multicolor_foundations_tyvar_untaps_and_reanimates_with_activation_only_haste() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Tyvar, Jubilant Brawler", Zone::Hand);
    let high_cost = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let returning = put(&mut game, p, "Rustvine Cultivator", Zone::Library);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.objects[enemy as usize].tapped = true;
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
    let mut plus = game.clone();
    activate(&mut plus, source, 0, Some(enemy));
    settle(&mut plus);
    assert_eq!(plus.counter_count(source, CounterKind::Loyalty), 4);
    assert!(!plus.object_view(enemy).tapped);
    let mut zero = game.clone();
    activate(&mut zero, source, 0, None);
    settle(&mut zero);
    assert_eq!(zero.counter_count(source, CounterKind::Loyalty), 4);

    activate(&mut game, source, 1, None);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);
    passes(&mut game);
    assert_eq!(game.object_view(returning).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].library.len(), 6);
    let object = game.object_ref(high_cost);
    reject(&mut game, Action::SelectGraveyardReturn { object });
    let object = game.object_ref(returning);
    act(&mut game, Action::SelectGraveyardReturn { object });
    if game
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut game, Action::FinishGraveyardReturn);
    }
    settle(&mut game);
    assert_eq!(game.object_view(returning).zone, Zone::Battlefield);
    assert!(!game.object_view(returning).tapped);
    assert!(game.object_view(returning).summoning_sick);
    let mut attacks = game.clone();
    attacks.state.step = Step::Attackers;
    attacks.state.pending = Pending::Attackers;
    reject(&mut attacks, Action::Attack { card: returning });
    activate(&mut game, returning, 0, None);
    settle(&mut game);
    assert_eq!(game.counter_count(returning, CounterKind::Oil), 1);
    assert!(game.object_view(returning).tapped);
}

fn proliferate(game: &mut Game, p: Player) {
    let spell = put(game, p, "Thirsting Roots", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode: 1 });
    pay(game);
    passes(game);
    act(game, Action::FinishProliferate);
}

#[test]
fn one_multicolor_foundations_venser_names_controlled_creature_and_grants_to_artifact() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Venser, Corpse Puppet", Zone::Battlefield);
    assert_eq!(game.object_view(source).toxic, 1);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    game.create_tokens(p.other(), Card::from_catalogue_id(6683), 1, false);
    for _ in 0..2 {
        proliferate(&mut game, p);
        act(&mut game, Action::ChooseMode { mode: 0 });
        settle(&mut game);
        assert_eq!(
            game.observe(p)
                .objects
                .iter()
                .filter(|o| o.controller == p
                    && o.zone == Zone::Battlefield
                    && o.name == "The Hollow Sentinel")
                .count(),
            1
        );
    }
    let token = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| {
            o.controller == p && o.zone == Zone::Battlefield && o.name == "The Hollow Sentinel"
        })
        .unwrap();
    assert!(token.is_token() && token.is_legendary());
    assert_eq!(
        (token.power, token.toughness, token.colors, token.kinds & 17),
        (3, 3, 0, 17)
    );
    proliferate(&mut game, p);
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    target(&mut game, token.id);
    settle(&mut game);
    assert!(
        game.object_view(token.id)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
}

#[test]
fn one_multicolor_foundations_jor_counts_equipped_creatures_not_equipment() {
    let p = Player::P0;
    for separate in [false, true] {
        let mut game = scenario(p);
        let source = put(
            &mut game,
            p,
            "Jor Kadeen, First Goldwarden",
            Zone::Battlefield,
        );
        let a = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let b = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        for recipient in [a, if separate { b } else { a }] {
            let equipment = put(&mut game, p, "Short Bow", Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(recipient)));
        }
        assert!(
            game.object_view(source)
                .keywords
                .contains(Keywords::TRAMPLE)
        );
        attack(&mut game, source);
        settle(&mut game);
        let size = if separate { 4 } else { 3 };
        assert_eq!(stats(&game, source), (size, size));
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            u64::from(separate)
        );
    }
}

#[test]
fn one_multicolor_foundations_sentry_counts_current_artifacts_even_outside_battlefield() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Cephalopod Sentry", Zone::Hand);
    let own = put(&mut game, p, "Candy Trail", Zone::Battlefield);
    let _enemy = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
    assert_eq!(stats(&game, source), (1, 5));
    cast(&mut game, source, None);
    settle(&mut game);
    assert!(game.object_view(source).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, source), (2, 5));
    game.move_object(own, Zone::Exile);
    assert_eq!(stats(&game, source), (1, 5));
    game.move_object(source, Zone::Graveyard);
    assert_eq!(stats(&game, source), (0, 5));
}

#[test]
fn one_multicolor_foundations_ezuri_pays_for_two_independent_proliferations_and_draws_twice() {
    let p = Player::P0;
    for pays in [false, true] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Ezuri, Stalker of Spheres", Zone::Hand);
        let oil = put(&mut game, p, "Candy Trail", Zone::Battlefield);
        game.add_counter(oil, CounterKind::Oil, 1);
        game.state.players[p.other().index()].poison_counters = 1;
        cast(&mut game, source, None);
        passes(&mut game);
        passes(&mut game);
        if pays {
            act(
                &mut game,
                Action::PayResolutionMana {
                    payment: [3, 0, 0, 0, 0, 0],
                },
            );
            let object = game.object_ref(oil);
            act(&mut game, Action::ProliferatePermanent { object });
            act(&mut game, Action::FinishProliferate);
            assert!(
                game.observe(p)
                    .proliferate_choice
                    .unwrap()
                    .selected_permanents
                    .is_empty()
            );
            act(&mut game, Action::ProliferatePlayer { player: p.other() });
            act(&mut game, Action::FinishProliferate);
            for _ in 0..2 {
                if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                    choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
                }
            }
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(oil, CounterKind::Oil),
            1 + u64::from(pays)
        );
        assert_eq!(
            game.observe(p).players[p.other().index()].poison_counters,
            1 + u64::from(pays)
        );
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            if pays { 2 } else { 0 }
        );
    }
}
