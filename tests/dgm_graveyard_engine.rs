//! Graveyard activations, combat triggers and pre-move power receipts.
use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

#[path = "support/dgm_graveyard_engine_fixtures.rs"]
mod fixtures;
use fixtures::*;

const P: Player = Player::P0;
const Q: Player = Player::P1;

const CAT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::bloodrush(
        ManaCost::with_symbols(0, &[ChoiceColor::Red]),
        &[Instruction::grow(Subject::Targets, 3, 3)],
    )],
    ..CardRules::EMPTY
};

fn branch_payment(g: &mut Game) {
    let pay = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayCosts { .. }))
        .unwrap();
    branch(g, pay);
}

#[test]
fn bloodrush_discards_the_exact_source_and_can_pump_an_opposing_attacker() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SHAMAN), (Card::GrizzlyBears, &CAT)]);
    for (actor, card, pool, result) in [
        (P, Card::HillGiant, [0, 0, 0, 1, 0, 1], (5, 3)),
        (Q, Card::GrizzlyBears, [0, 0, 0, 1, 0, 0], (5, 5)),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let source = spawn(&mut g, actor, card, Zone::Hand);
        let kept = spawn(&mut g, actor, card, Zone::Hand);
        if actor == Q {
            act(&mut g, Action::Pass);
        }
        reject(&mut g, activation(source, 0));
        attack(&mut g, attacker);
        if actor == Q {
            act(&mut g, Action::Pass);
        }
        reject(&mut g, activation(source, 0));
        g.state.players[actor.index()].mana = pool;
        branch(&mut g, activation(source, 0));
        reject(&mut g, target_card(other));
        branch(&mut g, target_card(attacker));
        assert_eq!(g.object_view(source).zone, Zone::Hand);
        branch_payment(&mut g);
        assert_eq!(g.state.players[actor.index()].mana, [0; 6]);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.object_view(kept).zone, Zone::Hand);
        assert_eq!(stats(&g, attacker), (2, 2));
        let mut stale = g.clone();
        stale.move_object(attacker, Zone::Hand);
        stale.move_object(attacker, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, attacker), (2, 2));
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(stats(&g, attacker), result);
        g.finish_cleanup();
        assert_eq!(stats(&g, attacker), (2, 2));
    }
}

#[test]
fn combat_damage_rechecks_the_same_graveyard_object_once_per_damage_step() {
    const STRIKER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::DOUBLE_STRIKE,
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &SHAMAN), (Card::GrizzlyBears, &STRIKER)]);
    let mut g = scenario(P);
    let shaman = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let opposing = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [first, second] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::FirstStrikeDamage);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.state.stack.len(), 1);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    let mut stale = g.clone();
    stale.move_object(shaman, Zone::Exile);
    stale.move_object(shaman, Zone::Graveyard);
    passes(&mut stale);
    assert_eq!(stale.state.pending, Pending::Priority);
    assert_eq!(stale.object_view(shaman).zone, Zone::Graveyard);
    assert_eq!(stale.state.players[P.index()].mana[5], 3);
    passes(&mut g);
    branch(&mut g, Action::DeclineResolutionMana);
    assert_eq!(g.object_view(shaman).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 14);
    assert_eq!(g.state.stack.len(), 1);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 3];
    passes(&mut g);
    let pay = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayResolutionMana { .. }))
        .unwrap();
    branch(&mut g, pay);
    assert_eq!(g.object_view(shaman).zone, Zone::Hand);
    assert_eq!(g.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn dying_in_the_same_damage_step_is_too_late_to_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SHAMAN)]);
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [attacker, other] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

const MOSS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::scavenge(ManaCost::with_symbols(
        4,
        &[ChoiceColor::Green; 2],
    ))],
    ..CardRules::EMPTY
};

fn grant(g: &Game, card: CardId, provider: CardId) -> Action {
    Action::AnnounceGraveyardGrant {
        source: g.object_ref(card),
        grantor: g.object_ref(provider),
        ability: 0,
    }
}

#[test]
fn one_scavenge_provider_reuses_target_and_payment_checks_across_matching_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    for width in [40, 384] {
        let mut g = scenario(P);
        let recipients: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Bear Cub", Zone::Graveyard))
            .collect();
        // The only legal target is last in the arena. A fresh search on
        // behalf of each card would visit the entire graveyard each time.
        let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        for payable in [false, true] {
            g.state.players[P.index()].mana = if payable { [0, 0, 0, 0, 1, 1] } else { [0; 6] };
            Game::limit_next_legality_check(300 * g.state.objects.len());
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "repeated scans at {width} cards, payable={payable}"
            );
            let actual: Vec<_> = menu
                .choices
                .into_iter()
                .filter(|action| matches!(action, Action::AnnounceGraveyardGrant { .. }))
                .collect();
            let expected: Vec<_> = recipients
                .iter()
                .filter(|_| payable)
                .map(|&card| grant(&g, card, provider))
                .collect();
            assert_eq!(actual, expected);
        }
    }
}

fn distinct_scavenge_recipients(payable: bool, protected: bool) {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    // One price, eighty distinct cards and a single creature on the battlefield.
    let cards: Vec<_> = Card::ALL
        .into_iter()
        .filter(|card| card.is_creature() && card.info().mana_cost == "{1}{G}")
        // Devoid creatures can have a green mana symbol but lack the color.
        .filter(|card| !protected || card.colors() & colors::GREEN != 0)
        .take(80)
        .map(|card| spawn(&mut g, P, card, Zone::Graveyard))
        .collect();
    assert_eq!(cards.len(), 80);
    let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    if protected {
        g.grant_keyword_effects(
            &[provider],
            g.object_ref(provider),
            Keywords::PROTECTION_GREEN,
        );
        assert!(g.keywords(provider).contains(Keywords::PROTECTION_GREEN));
    }
    g.state.players[P.index()].mana = if payable { [0, 0, 0, 0, 1, 1] } else { [0; 6] };
    Game::limit_next_legality_check(300 * g.state.objects.len());
    let menu = g.legal_action_space();
    assert!(
        !menu.manual_actions,
        "repeated scans for distinct cards, payable={payable}, protected={protected}"
    );
    let actual: Vec<_> = menu
        .choices
        .into_iter()
        .filter(|action| matches!(action, Action::AnnounceGraveyardGrant { .. }))
        .collect();
    let expected: Vec<_> = cards
        .into_iter()
        .filter(|_| payable && !protected)
        .map(|card| grant(&g, card, provider))
        .collect();
    assert_eq!(actual, expected);
}

#[test]
fn distinct_scavenge_cards_with_an_unpayable_price_share_the_failure() {
    distinct_scavenge_recipients(false, false);
}

#[test]
fn distinct_scavenge_cards_with_a_payable_price_keep_their_own_identity() {
    distinct_scavenge_recipients(true, false);
}

#[test]
fn distinct_scavenge_cards_cannot_target_the_sole_protected_creature() {
    distinct_scavenge_recipients(true, true);
}

#[test]
fn scavenge_rechecks_protection_and_the_price_of_the_next_legal_target() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let red = put(&mut g, P, "Goblin Piker", Zone::Graveyard);
    let green = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.grant_keyword_effects(
        &[provider],
        g.object_ref(provider),
        Keywords::PROTECTION_GREEN,
    );
    assert!(g.keywords(provider).contains(Keywords::PROTECTION_GREEN));
    g.state.players[P.index()].mana = [0, 0, 0, 1, 1, 0];
    let cheap = grant(&g, red, provider);
    let limited = grant(&g, green, provider);
    let menu = g.legal_actions();
    assert!(menu.contains(&cheap));
    assert!(!menu.contains(&limited));

    let kopala = put(&mut g, Q, "Kopala, Warden of Waves", Zone::Battlefield);
    let menu = g.legal_actions();
    assert!(menu.contains(&cheap));
    assert!(!menu.contains(&limited));
    reject(&mut g, limited.clone());
    g.state.players[P.index()].mana[5] = 2;
    assert!(g.legal_actions().contains(&limited));
    act(&mut g, limited);
    reject(&mut g, target_card(provider));
    act(&mut g, target_card(kopala));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn scavenge_distinguishes_identical_grantors_with_different_protection() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let red = put(&mut g, P, "Goblin Piker", Zone::Graveyard);
    let green = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let both = put(&mut g, P, "Burning-Tree Emissary", Zone::Graveyard);
    let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let last = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.grant_keyword_effects(&[first], g.object_ref(first), Keywords::PROTECTION_GREEN);
    g.grant_keyword_effects(&[last], g.object_ref(last), Keywords::PROTECTION_RED);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 1, 0];
    let grants: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::AnnounceGraveyardGrant { .. }))
        .collect();
    assert_eq!(
        grants,
        [
            grant(&g, red, first),
            grant(&g, red, last),
            grant(&g, green, first),
            grant(&g, green, last),
        ]
    );
    let illegal = grant(&g, both, first);
    reject(&mut g, illegal);
    // A grantor can supply the ability even when it cannot be the target.
    for (card, legal, blocked) in [(red, first, last), (green, last, first)] {
        let mut play = g.clone();
        act(&mut play, grant(&g, card, blocked));
        reject(&mut play, target_card(blocked));
        act(&mut play, target_card(legal));
        pay(&mut play);
        settle(&mut play);
        assert_eq!(play.counter_count(legal, CounterKind::PlusOne), 2);
    }
}

#[test]
fn scavenge_checks_restricted_mana_against_the_actual_graveyard_creature() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let land = put(&mut g, P, "Secluded Courtyard", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let elf = put(&mut g, P, "Elvish Visionary", Zone::Graveyard);
    let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let matching = grant(&g, bear, provider);
    let wrong = grant(&g, elf, provider);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    for tapped in [false, true] {
        if tapped {
            act(
                &mut g,
                Action::ActivateMana {
                    card: land,
                    ability: 1,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: [0, 0, 0, 0, 1, 0],
                },
            );
        }
        let menu = g.legal_actions();
        assert!(menu.contains(&matching));
        assert!(!menu.contains(&wrong));
        reject(&mut g, wrong.clone());
    }
    act(&mut g, matching);
    act(&mut g, target_card(provider));
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn scavenge_grants_share_eligibility_and_readiness_before_expanding_payable_actions() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    for width in [40, 171] {
        let mut g = scenario(P);
        let providers: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield))
            .collect();
        let lands: Vec<_> = (0..width)
            .map(|_| put(&mut g, P, "Forest", Zone::Graveyard))
            .collect();
        g.state.players[P.index()].mana = [0; 6];
        let mut card = lands[0];
        for (creature, payable) in [(false, false), (true, false), (true, true)] {
            if payable {
                g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
            } else if creature {
                card = put(&mut g, P, "Bear Cub", Zone::Graveyard);
            }
            let budget = 300 * g.state.objects.len();
            let emitted = if payable { width } else { 0 };
            Game::limit_next_legality_check(budget + 10 * emitted);
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "repeated scavenge scans at {width} grantors, creature={creature}, payable={payable}"
            );
            let actual: Vec<_> = menu
                .choices
                .into_iter()
                .filter(|action| matches!(action, Action::AnnounceGraveyardGrant { .. }))
                .collect();
            let expected: Vec<_> = providers
                .iter()
                .take(emitted)
                .map(|&provider| grant(&g, card, provider))
                .collect();
            assert_eq!(actual, expected);
            for (provider, legal) in [(providers[width - 1], payable), (lands[0], false)] {
                let request = grant(&g, card, provider);
                Game::limit_next_legality_check(budget);
                assert_eq!(
                    g.check_work(
                        || g.visit_requested_actions(Some(&request), |action| action == request)
                    ),
                    Some(legal),
                    "scavenge lookup at {width} grantors, creature={creature}, payable={payable}"
                );
            }
        }
    }
}

#[test]
fn scavenge_target_search_skips_graveyard_lands_before_the_first_creature() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    // Only the providers are legal targets. Even one raw request would
    // multiply these lists if it checked land and graveyard targeting
    // prohibitions before ruling out off-battlefield cards.
    for _ in 0..384 {
        put(&mut g, P, "Forest", Zone::Graveyard);
    }
    for _ in 0..383 {
        put(&mut g, P, "Hill Giant", Zone::Battlefield);
    }
    let last = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let request = grant(&g, card, last);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    Game::limit_next_legality_check(300 * g.state.objects.len());
    assert_eq!(
        g.check_work(|| g.visit_requested_actions(Some(&request), |action| action == request)),
        Some(true)
    );
}

#[test]
fn scavenge_and_unearth_keep_exact_grants_in_order_across_suppression_and_control_changes() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bronze Sable", Zone::Graveyard);
    let theirs = put(&mut g, Q, "Bronze Sable", Zone::Graveyard);
    let first = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let visible = |game: &Game, id| {
        game.object_view(id)
            .abilities
            .into_iter()
            .flat_map(|abilities| abilities.grants)
            .map(|grant| grant.grantor)
            .collect::<Vec<_>>()
    };
    g.state.players[P.index()].mana = [0; 6];
    assert!(g.object_has_rules_abilities(own));
    assert!(additional_costs::has_craft_activated_ability(&g, own));
    assert_eq!(visible(&g, own), [g.object_ref(first)]);
    assert!(visible(&g, theirs).is_empty());
    let original = grant(&g, own, first);
    reject(&mut g, original.clone());

    let unearth = put(&mut g, P, "Mishra, Tamer of Mak Fawa", Zone::Battlefield);
    let last = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let order = [first, unearth, last];
    assert_eq!(visible(&g, own), order.map(|id| g.object_ref(id)));
    g.state.players[P.index()].mana = [8; 6];
    let actions = |game: &Game| {
        game.legal_actions()
            .into_iter()
            .filter(|a| matches!(a, Action::AnnounceGraveyardGrant { .. }))
            .collect::<Vec<_>>()
    };
    assert_eq!(actions(&g), order.map(|id| grant(&g, own, id)));

    let source = g.object_ref(first);
    g.remove_abilities_exact(&[source], source, P, AnimationDuration::Permanent);
    g.change_controller(g.object_ref(last), Q);
    reject(&mut g, original);
    assert_eq!(visible(&g, own), [g.object_ref(unearth)]);
    assert_eq!(visible(&g, theirs), [g.object_ref(last)]);
    assert_eq!(actions(&g), [grant(&g, own, unearth)]);
}

#[test]
fn printed_and_granted_scavenge_have_distinct_costs_and_live_grantors() {
    const PROHIBIT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
        }],
        ..CardRules::EMPTY
    };
    let prison = Card::from_name("Prophetic Prism").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &PROVIDER),
        (Card::GrizzlyBears, &MOSS),
        (prison, &PROHIBIT),
    ]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, Card::GrizzlyBears, Zone::Graveyard);
    let printed = activation(card, 0);
    reject(&mut g, printed.clone());
    let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let granted = grant(&g, card, provider);
    let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
    let noncreature = put(&mut g, P, "Forest", Zone::Graveyard);
    for wrong in [opponent, noncreature, provider] {
        let action = grant(&g, wrong, provider);
        reject(&mut g, action);
    }
    let mut stale = g.clone();
    stale.move_object(provider, Zone::Hand);
    stale.move_object(provider, Zone::Battlefield);
    reject(&mut stale, granted.clone());
    let r = stale.object_ref(provider);
    stale.remove_abilities_exact(&[r], r, P, AnimationDuration::EndOfTurn);
    let removed = grant(&stale, card, provider);
    reject(&mut stale, removed);
    assert!(stale.legal_actions().contains(&printed));
    let mut prohibited = g.clone();
    spawn(&mut prohibited, Q, prison, Zone::Battlefield);
    let mut wrong_time = g.clone();
    wrong_time.state.step = Step::Upkeep;
    for a in [&printed, &granted] {
        reject(&mut prohibited, a.clone());
        reject(&mut wrong_time, a.clone());
        assert!(g.legal_actions().contains(a));
    }
    put(&mut g, P, "Embalmer's Tools", Zone::Battlefield);
    for (action, pool) in [
        (granted, [0, 0, 0, 0, 1, 0]),
        (printed.clone(), [0, 0, 0, 0, 2, 3]),
    ] {
        let mut play = g.clone();
        play.state.players[P.index()].mana = pool;
        if action != printed {
            reject(&mut play, printed.clone());
        }
        branch(&mut play, action);
        reject(&mut play, target_card(card));
        branch(&mut play, target_card(target));
        assert_eq!(play.object_view(card).zone, Zone::Graveyard);
        branch_payment(&mut play);
        assert_eq!(play.state.players[P.index()].mana, [0; 6]);
        assert_eq!(play.object_view(card).zone, Zone::Exile);
        assert_eq!(play.object_view(opponent).zone, Zone::Graveyard);
        assert_eq!(stats(&play, target), (2, 2));
        let mut stale = play.clone();
        stale.move_object(target, Zone::Hand);
        stale.move_object(target, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, target), (2, 2));
        assert_eq!(stale.object_view(card).zone, Zone::Exile);
        play.move_object(provider, Zone::Graveyard);
        settle(&mut play);
        assert_eq!(play.counter_count(target, CounterKind::PlusOne), 3);
    }
}

#[test]
fn scavenge_uses_the_recipient_mana_symbols_and_zero_for_x() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    assert!(
        Card::HillGiant
            .activation_cost_options_for(0, Card::Forest)
            .next()
            .is_none()
    );
    for (name, pool, life) in [
        ("Dryad Militant", [0, 0, 0, 0, 1, 0], 0),
        ("Dryad Militant", [1, 0, 0, 0, 0, 0], 0),
        ("Walking Ballista", [0; 6], 0),
        ("Ornithopter", [0; 6], 0),
        ("Omnath, Locus of All", [1, 1, 0, 1, 1, 0], 2),
        ("Omnath, Locus of All", [1, 1, 1, 1, 1, 0], 0),
    ] {
        let mut g = scenario(Q);
        let provider = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, Q, name, Zone::Graveyard);
        let power = stats(&g, card).0;
        let action = grant(&g, card, provider);
        g.state.players[Q.index()].mana = pool;
        if life != 0 {
            let mut prohibited = g.clone();
            put(&mut prohibited, P, "Karn's Sylex", Zone::Battlefield);
            reject(&mut prohibited, action.clone());
            let mut short = g.clone();
            short.state.players[Q.index()].life = 1;
            reject(&mut short, action.clone());
        }
        branch(&mut g, action);
        if let Some(a) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::ChooseActivationCost { .. }))
        {
            branch(&mut g, a);
        }
        branch(&mut g, target_card(provider));
        assert_eq!(g.state.players[Q.index()].life, 20);
        branch_payment(&mut g);
        assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
        assert_eq!(g.state.players[Q.index()].life, 20 - life);
        assert_eq!(g.object_view(card).zone, Zone::Exile);
        settle(&mut g);
        assert_eq!(stats(&g, provider), (2 + power, 2 + power));
    }
}

#[test]
fn scavenge_freezes_the_power_before_exiling_the_only_creature() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let mut g = scenario(P);
    let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let card = put(&mut g, P, "Tarmogoyf", Zone::Graveyard);
    let land = put(&mut g, Q, "Forest", Zone::Graveyard);
    let action = grant(&g, card, provider);
    act(&mut g, action);
    act(&mut g, target_card(provider));
    assert_eq!(stats(&g, card).0, 2);
    pay(&mut g);
    g.move_object(land, Zone::Exile);
    assert_eq!(stats(&g, card).0, 0);
    settle(&mut g);
    assert_eq!(g.counter_count(provider, CounterKind::PlusOne), 2);
}

const BURST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::RETURN_TO_HAND_COUNTED,
            Instruction::if_any_counted(2),
            Instruction::SelectGroup(1),
            Instruction::DamageByTargetPower { power_group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
const FLESH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::exile_counted(CREATURE_KIND),
            Instruction::if_any_counted(3),
            Instruction::RememberCount(AmountValue::TargetCreaturePower),
            Instruction::SelectGroup(1),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};
struct PreventMove;
impl Drop for PreventMove {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
    }
}

#[test]
fn target_power_is_sampled_before_the_successful_graveyard_move_only() {
    for (rule, owner, destination) in [(&BURST, P, Zone::Hand), (&FLESH, Q, Zone::Exile)] {
        let _rules = fixture_rules::activate(&[(Card::Shock, rule)]);
        let mut g = scenario(P);
        let spell = spawn(&mut g, P, Card::Shock, Zone::Hand);
        let donor = put(&mut g, owner, "Tarmogoyf", Zone::Graveyard);
        let recipient = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        assert_eq!(stats(&g, donor).0, 1);
        announce(
            &mut g,
            spell,
            &[Target::Card(donor), Target::Card(recipient)],
        );
        put(&mut g, P, "Forest", Zone::Graveyard);
        assert_eq!(stats(&g, donor).0, 2);
        let mut stale = g.clone();
        stale.move_object(recipient, Zone::Hand);
        stale.move_object(recipient, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.object_view(donor).zone, destination);
        assert_eq!(stale.object_view(recipient).damage, 0);
        assert_eq!(stats(&stale, recipient), (6, 6));
        let mut stale = g.clone();
        stale.move_object(donor, Zone::Exile);
        stale.move_object(donor, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(donor).zone, Zone::Graveyard);
        assert_eq!(stale.object_view(recipient).damage, 0);
        assert_eq!(stats(&stale, recipient), (6, 6));
        {
            let mut prevented = g.clone();
            let _prevent = PreventMove;
            zone_replacements::TEST_PREVENT_ZONE_MOVE
                .with(|rule| rule.set(Some(g.object_ref(donor))));
            settle(&mut prevented);
            assert_eq!(prevented.object_view(donor).zone, Zone::Graveyard);
            assert_eq!(prevented.object_view(recipient).damage, 0);
            assert_eq!(stats(&prevented, recipient), (6, 6));
        }
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(donor).zone, destination);
        if destination == Zone::Hand {
            assert_eq!(g.object_view(recipient).damage, 2);
            assert_eq!(stats(&g, recipient), (6, 6));
        } else {
            assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 2);
            assert_eq!(g.object_view(recipient).damage, 0);
        }
    }
}

#[test]
fn a_counted_return_clamps_negative_power_and_allows_a_player_target() {
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(-2, 4),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &BURST), (Card::GrizzlyBears, &NEGATIVE)]);
    for (donor, life) in [(Card::GrizzlyBears, 20), (Card::HillGiant, 17)] {
        let mut g = scenario(P);
        let spell = spawn(&mut g, P, Card::Shock, Zone::Hand);
        let source = spawn(&mut g, P, donor, Zone::Graveyard);
        announce(&mut g, spell, &[Target::Card(source), Target::Player(Q)]);
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Hand);
        assert_eq!(g.state.players[Q.index()].life, life);
    }
}

fn begin_mill(g: &mut Game, source: CardId) {
    branch(g, activation(source, 0));
    branch(g, Action::BeginOrderedCosts);
    let clauses = g.observe(P).cast_costs.unwrap().clauses;
    assert_eq!(clauses.len(), 2);
    assert!(clauses.iter().any(|c| c.clause == CastCostClause::Mill(4)));
    assert!(clauses.iter().any(|c| c.clause == CastCostClause::Mana));
    reject(g, Action::ChooseCastCost { clause: 2 });
}

fn clause(g: &mut Game, kind: CastCostClause) {
    let clause = g
        .observe(P)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|c| c.clause == kind && !c.paid)
        .unwrap() as u16;
    branch(g, Action::ChooseCastCost { clause });
    if kind == CastCostClause::Mana {
        branch_payment(g);
    }
}

#[test]
fn mill_only_requires_four_cards_and_accepts_both_payment_orders_without_discard() {
    use CastCostClause::{Mana, Mill};
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SKELETON)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, Card::HillGiant, Zone::Graveyard);
    g.state.players[P.index()].mana = [0, 0, 1, 0, 1, 2];
    while g.library_card_count(P) > 4 {
        let id = g.top_library_card(P).unwrap();
        g.move_object(id, Zone::Exile);
    }
    let top = g.top_library_card(P).unwrap();
    let mut short = g.clone();
    short.move_object(top, Zone::Exile);
    reject(&mut short, activation(source, 0));
    let mut unpaid = g.clone();
    unpaid.state.players[P.index()].mana[4] = 0;
    reject(&mut unpaid, activation(source, 0));
    let mut wrong_time = g.clone();
    wrong_time.state.step = Step::Upkeep;
    reject(&mut wrong_time, activation(source, 0));
    for order in [[Mill(4), Mana], [Mana, Mill(4)]] {
        let mut play = g.clone();
        begin_mill(&mut play, source);
        let mut milled = false;
        for kind in order {
            clause(&mut play, kind);
            milled |= kind == Mill(4);
            assert_eq!(play.library_card_count(P), if milled { 0 } else { 4 });
            assert_eq!(play.observe(Q).objects.iter().any(|o| o.id == top), milled);
        }
        assert_eq!(play.state.players[P.index()].mana, [0; 6]);
        assert_eq!(play.state.stack.len(), 1);
        assert_eq!(play.object_view(source).zone, Zone::Graveyard);
        let mut stale = play.clone();
        stale.move_object(source, Zone::Exile);
        stale.move_object(source, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
        assert_eq!(stale.library_card_count(P), 0);
        settle(&mut play);
        assert_eq!(play.object_view(source).zone, Zone::Battlefield);
        assert!(!play.object_view(source).tapped);
    }
}

#[test]
fn mill_waits_for_replacements_and_stacks_land_triggers_above_the_activation() {
    use CastCostClause::{Mana, Mill};
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SKELETON)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, Card::HillGiant, Zone::Graveyard);
    put(&mut g, P, "Hedge Shredder", Zone::Battlefield);
    let land = g.top_library_card(P).unwrap();
    let mut replaced = g.clone();
    put(&mut replaced, Q, "Rest in Peace", Zone::Battlefield);
    let top = put(&mut replaced, P, "Progenitus", Zone::Library);
    begin_mill(&mut replaced, source);
    clause(&mut replaced, Mill(4));
    assert!(replaced.observe(P).zone_replacement_choice.is_some());
    assert!(replaced.observe(Q).zone_replacement_choice.is_none());
    branch(
        &mut replaced,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    assert_eq!(replaced.object_view(top).zone, Zone::Exile);
    assert_eq!(replaced.object_view(land).zone, Zone::Exile);
    clause(&mut replaced, Mana);
    assert_eq!(replaced.state.stack.len(), 1);
    settle(&mut replaced);
    assert_eq!(replaced.object_view(source).zone, Zone::Battlefield);
    begin_mill(&mut g, source);
    clause(&mut g, Mill(4));
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    clause(&mut g, Mana);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(g.object_view(land).tapped);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
}
