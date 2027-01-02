//! Shared mana grants and mana-production events.
use crate::{forks::branch, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const MANA_GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::ControlledKindAndSubtype {
                kinds: CREATURE_KIND,
                subtype: "Goblin",
            },
            ManaProduction::any_color(1),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn subtype_mana_keeps_registry_order_across_multiple_types_and_shared_providers() {
    const SHARED: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::tap_mana(
                ManaRecipients::Controlled(CREATURE_KIND),
                ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
            )],
        }],
        ..MANA_GRANT
    };
    let human = Card::from_name("Katilda, Dawnhart Prime").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &MANA_GRANT),
        (Card::GrizzlyBears, &SHARED),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let one = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let two = spawn(&mut g, p, human, Zone::Battlefield);
    let three = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let four = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let changeling = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let noncreature = put(&mut g, p, "Boggart Mischief", Zone::Battlefield);
    let providers = |game: &Game, id| {
        game.characteristic_query()
            .mana_grants(id)
            .iter()
            .map(|m| m.source.card)
            .collect::<Vec<_>>()
    };
    assert_eq!(providers(&g, changeling), [one, two, three, four]);
    assert!(providers(&g, noncreature).is_empty());
    g.state.objects[two as usize].controller = p.other();
    assert_eq!(providers(&g, changeling), [one, three, four]);
    let target = g.object_ref(changeling);
    g.remove_abilities_exact(&[target], target, p, AnimationDuration::Permanent);
    assert!(providers(&g, changeling).is_empty());
    let later = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    assert_eq!(providers(&g, changeling), [later]);
}

fn verify_payment(g: &mut Game, tap: Action) {
    let payer = g.actor().unwrap();
    let revision = g.revision();
    let attempt = g.observe(payer).attempt.unwrap().attempt_id;
    let before = g.snapshot();
    let options = Default::default();
    let plan = g
        .plan_mana_payment(payer, revision, attempt, &options)
        .unwrap();
    assert_eq!(g.snapshot(), before);
    assert_eq!(plan.status, rustmage::AutoTapStatus::Completed, "{plan:?}");
    assert_eq!(plan.actions.first(), Some(&tap));
    let mut manual = g.clone();
    for action in &plan.actions {
        branch(&mut manual, action.clone());
    }
    assert_eq!(
        g.auto_pay_mana(payer, revision, attempt, &options).unwrap(),
        plan
    );
    assert_eq!(g.snapshot(), manual.snapshot());
    manual.restore(&before).unwrap();
    assert_eq!(manual.snapshot(), before);
}

#[test]
fn a_granted_tap_can_fund_a_spell_only_while_its_recipient_can_tap() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MANA_GRANT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let grantor = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let card = put(&mut g, p, "Goblin Assailant", Zone::Battlefield);
        let opt = put(&mut g, p, "Opt", Zone::Hand);
        let cast = Action::AnnounceCast { card: opt };
        let source = g.object_ref(grantor);
        let tap = |production| Action::TapGrantedMana {
            card,
            grantor: source,
            production,
        };
        let blue = tap([0, 1, 0, 0, 0, 0]);
        assert!(g.observe(p.other()).actions.is_empty());
        let menu = g.observe(p).actions;
        for color in 0..5 {
            let mut output = [0; 6];
            output[color] = 1;
            assert!(menu.contains(&tap(output)));
        }
        reject(&mut g, tap([0, 0, 0, 0, 0, 1]));
        let mut sick = g.clone();
        sick.state.objects[card as usize].summoning_sick = true;
        reject(&mut sick, blue.clone());
        reject(&mut sick, cast.clone());
        let mut removed = g.clone();
        removed.move_object(grantor, Zone::Exile);
        reject(&mut removed, blue.clone());
        reject(&mut removed, cast.clone());
        branch(&mut g, cast);
        verify_payment(&mut g, blue);
        assert!(g.state.objects[card as usize].tapped);
        assert!(!g.state.objects[grantor as usize].tapped);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 1);
    }
}

#[test]
fn subtype_mana_visits_only_matching_providers_after_one_index_pass() {
    // Non-Goblin providers separate the number of grants from the army size.
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MANA_GRANT)]);
    let p = Player::P0;
    for width in [1, 40, 171] {
        for (providers, recipients) in [(1, width), (width, 1), (width, width)] {
            let mut g = scenario(p);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut g, p, Card::HillGiant, Zone::Battlefield))
                .collect();
            let army: Vec<_> = (0..width)
                .map(|i| {
                    put(
                        &mut g,
                        p,
                        if i < recipients {
                            "Goblin Assailant"
                        } else {
                            "Bear Cub"
                        },
                        Zone::Battlefield,
                    )
                })
                .collect();
            let rival = put(&mut g, p.other(), "Goblin Assailant", Zone::Battlefield);
            let emitted = providers * recipients;
            let budget = 200 * g.state.objects.len() + 20 * emitted;
            for attacking in [false, true] {
                if attacking {
                    g.state.attackers.extend(army.iter().map(|&card| Attacker {
                        card,
                        defender: Some(CombatDefender::Player(p.other())),
                        blocked: false,
                    }));
                }
                Game::limit_next_legality_check(budget);
                let layers = g
                    .check_work(|| ability_evaluation::evaluate_abilities(&g))
                    .expect("bounded layer-six evaluation");
                Game::take_mana_grant_provider_rows();
                Game::limit_next_legality_check(budget);
                g.check_work(|| {
                    let query = g.characteristic_query();
                    for (i, &id) in army.iter().chain(&sources).chain([&rival]).enumerate() {
                        let grants = query.mana_grants(id);
                        let expected = if i < recipients { &sources[..] } else { &[] };
                        assert_eq!(
                            layers.result.objects[id as usize].mana.len(),
                            expected.len()
                        );
                        assert!(
                            grants
                                .iter()
                                .map(|row| row.source.card)
                                .eq(expected.iter().copied())
                        );
                    }
                })
                .unwrap_or_else(|| panic!(
                    "mana query exhausted {budget} units with {width} creatures, {providers} providers, {recipients} recipients, attacking={attacking} after {} provider visits",
                    Game::take_mana_grant_provider_rows()
                ));
                let visited = Game::take_mana_grant_provider_rows();
                assert!(
                    visited <= providers + emitted,
                    "{visited} provider visits for {providers} sources and {emitted} grants"
                );
                if !attacking && emitted <= width {
                    Game::take_mana_grant_provider_rows();
                    let actions = g.legal_actions();
                    assert_eq!(
                        actions
                            .iter()
                            .filter(|action| matches!(action, Action::TapGrantedMana { .. }))
                            .count(),
                        5 * emitted,
                    );
                    let visited = Game::take_mana_grant_provider_rows();
                    assert!(
                        visited <= providers + emitted,
                        "{visited} provider visits in the menu for {emitted} grants"
                    );
                }
            }
        }
    }
}
