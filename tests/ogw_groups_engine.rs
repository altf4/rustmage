//! One object can be chosen in two groups but cannot be spent twice.
use crate::{iko::branch, support::*};
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const GROUPS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(2, TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::SelectGroup(1),
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn control_untap_and_haste_use_only_the_second_group_even_after_overlap() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &GROUPS)]);
    for select in [false, true] {
        let p = Player::P1;
        let mut g = scenario(p);
        let [first, second] =
            [(); 2].map(|_| put(&mut g, p.other(), "Bear Cub", Zone::Battlefield));
        for id in [first, second] {
            g.state.objects[id as usize].tapped = true;
        }
        let card = spawn(&mut g, p, Card::Divination, Zone::Hand);
        let aim = |id| Action::ChooseTarget {
            target: Target::Card(id),
        };
        act(&mut g, Action::AnnounceCast { card });
        if select {
            act(&mut g, aim(first));
            reject(&mut g, aim(first));
            act(&mut g, aim(second));
        } else {
            act(&mut g, Action::FinishTargets);
        }
        branch(&mut g, aim(second));
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(second, Zone::Exile);
        stale.move_object(second, Zone::Battlefield);
        settle(&mut stale);
        settle(&mut g);
        let n = 2 + i128::from(select);
        for world in [&g, &stale] {
            assert_eq!(stats(world, first), (n, n));
            assert_eq!(world.object_view(first).controller, p.other());
            assert!(world.object_view(first).tapped);
            assert!(!world.keywords(first).contains(Keywords::HASTE));
        }
        assert_eq!(stats(&stale, second), (2, 2));
        assert_eq!(stale.object_view(second).controller, p.other());
        assert_eq!(stats(&g, second), (n, n));
        assert_eq!(g.object_view(second).controller, p);
        assert!(!g.object_view(second).tapped);
        assert!(g.keywords(second).contains(Keywords::HASTE));
        g.finish_cleanup();
        assert_eq!(g.object_view(second).controller, p.other());
        assert!(!g.keywords(second).contains(Keywords::HASTE));
    }
}

#[test]
fn cohort_reserves_both_taps_and_only_the_source_has_a_tap_symbol() {
    const PAIR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[
            ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    additional: Some(AdditionalCost {
                        kind: EffectChoiceKind::TapPermanents(1),
                        filter: SacrificeFilter {
                            subtype: Some("Ally"),
                            other: true,
                            ..SacrificeFilter::ANY
                        },
                    }),
                    ..ActivationCost::mana(ManaCost {
                        generic: 1,
                        colored: [0; 6],
                    })
                },
                &[Instruction::gain_life(1)],
            ),
            ActivatedAbility::TAP_COLORLESS,
        ],
        ..CardRules::EMPTY
    };
    let ally = Card::from_name("Wartime Protestors").unwrap();
    let _rules = fixture_rules::activate(&[(ally, &PAIR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, ally, Zone::Battlefield);
    let enemy = spawn(&mut g, p.other(), ally, Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let start = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, start.clone());
    let helper = spawn(&mut g, p, ally, Zone::Battlefield);
    g.state.players[0].mana = [0; 6];
    reject(&mut g, start.clone());
    g.state.players[0].mana[5] = 1;
    g.state.objects[source as usize].summoning_sick = true;
    reject(&mut g, start.clone());
    g.state.objects[source as usize].summoning_sick = false;
    g.state.objects[helper as usize].summoning_sick = true;
    branch(&mut g, start);
    for id in [source, enemy, bear] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(helper);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(source).tapped && g.object_view(helper).tapped);
    assert!(!g.object_view(bear).tapped && !g.object_view(enemy).tapped);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn group_color_count_and_recipients_are_frozen_together_on_resolution() {
    const BOOST: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::affect_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Ally")]),
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    keywords: Keywords::NONE,
                    amount: AmountValue::Stat(StatValue::Colors(CountFilter {
                        subtype: Some("Ally"),
                        ..CountFilter::controlled(CREATURE_KIND)
                    })),
                },
            )],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Divination, &BOOST)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let white = put(&mut g, p, "Kor Sky Climber", Zone::Battlefield);
    let second = put(&mut g, p, "Makindi Aeronaut", Zone::Battlefield);
    let clear = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let green = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let black = put(&mut g, p.other(), "Vampire Envoy", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    let red = put(&mut g, p, "Wartime Protestors", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, red), (6, 6));
    g.move_object(red, Zone::Hand);
    let late = put(&mut g, p, "Tajuru Pathwarden", Zone::Battlefield);
    assert_eq!(stats(&g, late), (5, 4));
    assert_eq!(stats(&g, white), (5, 4));
    assert_eq!(stats(&g, second), (3, 5));
    assert_eq!(stats(&g, clear), (3, 3));
    assert_eq!(stats(&g, green), (2, 2));
    assert_eq!(stats(&g, black), (1, 4));
    g.finish_cleanup();
    assert_eq!(stats(&g, white), (3, 2));
    assert_eq!(stats(&g, clear), (1, 1));
}
