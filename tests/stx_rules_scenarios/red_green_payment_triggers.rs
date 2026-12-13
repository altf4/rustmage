//! Nontoken death replacements and sorcery-timed mana follow the same public rules as their costs.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DEATH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpposingNontokenCreatureDeath {
            ability: 0,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0; 6],
                    generic: 2,
                },
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::DrakeToken,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const PRODUCED: Mana = [0, 0, 0, 1, 0, 2];
const RETURN_MANA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        cost: ActivationCost {
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter {
                    source_only: true,
                    other: false,
                    kinds: 1,
                    tokens: None,
                    nonland: false,
                    keywords: Keywords::NONE,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(PRODUCED))],
    }],
    ..CardRules::EMPTY
};

#[test]
fn only_the_chosen_replacement_grants_the_independent_optional_payment() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    put(&mut g, p, "Rest in Peace", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(p.other()));
    let apply = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::ExileReflexive {
            source: g.object_ref(provider),
            ability: 0,
        },
    };
    let checkpoint = g.snapshot();
    let mut plain = g.clone();
    act(
        &mut plain,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Exile,
        },
    );
    settle(&mut plain);
    assert_eq!(plain.object_view(victim).zone, Zone::Exile);
    assert_eq!(plain.controlled_token_ids(p).count(), 0);
    let index = g.legal_actions().iter().position(|a| a == &apply).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p.other(), g.revision(), index).unwrap();
    act(&mut g, apply);
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.move_object(provider, Zone::Hand);
    for _ in 0..12 {
        if g.legal_actions().contains(&Action::DeclineResolutionMana) {
            break;
        }
        choose(&mut g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert_eq!(g.actor(), Some(p));
    let mut no = g.clone();
    act(&mut no, Action::DeclineResolutionMana);
    settle(&mut no);
    assert_eq!(no.controlled_token_ids(p).count(), 0);
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 1);
    g.restore(&checkpoint).unwrap();
    assert_eq!(g.actor(), Some(p.other()));
}

#[test]
fn own_creatures_and_opposing_tokens_do_not_create_the_reflexive_ability() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.create_tokens(p.other(), Card::DrakeToken, 1, false);
    let token = g.controlled_token_ids(p.other()).next().unwrap();
    for victim in [own, token] {
        let spell = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(victim)));
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p).count(), 0);
    }
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    assert_eq!(g.controlled_token_ids(p.other()).count(), 0);
}

#[test]
fn returning_the_mana_source_requires_sorcery_timing_and_finishes_before_priority() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_MANA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    g.state.objects[source as usize].summoning_sick = true;
    let spell = put(&mut g, p, "Goblin Piker", Zone::Hand);
    let wrong = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let start = Action::AnnounceCast { card: spell };
    let mana = Action::AnnounceMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        production: PRODUCED,
    };
    reject(&mut g, start.clone());
    let mut timing = g.clone();
    timing.state.step = Step::Upkeep;
    reject(&mut timing, mana.clone());
    let mut paying = g.clone();
    paying.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut paying, start);
    reject(&mut paying, mana.clone());
    let saved = g.snapshot();
    act(&mut g, mana);
    let object = g.object_ref(wrong);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    let object = g.object_ref(source);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].mana, PRODUCED);
    assert!(g.state.stack.is_empty());
    cast(&mut g, spell, None);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    g.restore(&saved).unwrap();
    assert!(g.on_battlefield(source));
}

#[test]
fn mixed_deaths_match_projected_costs_and_only_the_chosen_physical_replacement_can_be_paid() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &DEATH)]);
    let p = Player::P0;
    let mut starting = scenario(p);
    let provider = spawn(
        &mut starting,
        p.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let physical = put(&mut starting, p, "Bear Cub", Zone::Battlefield);
    starting.create_tokens(p, Card::DrakeToken, 1, false);
    let token = starting.controlled_token_ids(p).next().unwrap();
    let creature = starting.object_ref(physical);
    let token = starting.object_ref(token);
    let provider = starting.object_ref(provider);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        source: None,
        reserve: Some((
            creature,
            AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    source_only: false,
                    other: false,
                    kinds: 1,
                    tokens: None,
                    nonland: false,
                    keywords: Keywords::NONE,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            },
        )),
    };
    for competing in [false, true] {
        let mut g = starting.clone();
        if competing {
            put(&mut g, p, "Rest in Peace", Zone::Battlefield);
        }
        let saved = g.snapshot();
        let world = FundingState::from_game(&g, &goal);
        let mut seen = 0;
        world.cost_departures(&[creature, token], Zone::Graveyard, &mut |next| {
            assert_eq!(next.object(physical).zone, Zone::Exile);
            assert_eq!(
                next.object(token.card).zone,
                if competing {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
            assert_eq!(next.controlled_creatures_died(p), u64::from(!competing));
            seen += 1;
            false
        });
        assert!(seen > 0);
        assert_eq!(g.snapshot(), saved);
        let wipe = put(&mut g, p, "Day of Judgment", Zone::Hand);
        cast(&mut g, wipe, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        if competing {
            let option = Action::ChooseZoneReplacement {
                effect: ZoneReplacementKind::ExileReflexive {
                    source: provider,
                    ability: 0,
                },
            };
            assert_eq!(g.actor(), Some(p));
            assert_eq!(
                g.observe(p).zone_replacement_choice.unwrap().card,
                Card::from_name("Bear Cub")
            );
            let mut plain = g.clone();
            act(
                &mut plain,
                Action::ChooseZoneReplacement {
                    effect: ZoneReplacementKind::Exile,
                },
            );
            settle(&mut plain);
            assert_eq!(plain.controlled_token_ids(p.other()).count(), 0);
            act(&mut g, option);
        }
        for _ in 0..12 {
            if g.legal_actions().contains(&Action::DeclineResolutionMana) {
                break;
            }
            choose(&mut g, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(g.actor(), Some(p.other()));
        assert_eq!(g.object_view(physical).zone, Zone::Exile);
        assert_eq!(g.controlled_token_ids(p).count(), 0);
        choose(&mut g, |action| {
            matches!(action, Action::PayResolutionMana { .. })
        });
        settle(&mut g);
        assert_eq!(g.controlled_token_ids(p.other()).count(), 1);
    }
}
