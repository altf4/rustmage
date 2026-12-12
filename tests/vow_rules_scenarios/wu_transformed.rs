use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const UPKEEP: TriggerCondition = TriggerCondition::AtStep {
    step: TriggerStep::Upkeep,
    relation: CastRelation::You,
    guard: StepGuard::Always,
};
const JUDGE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::Fixed(1),
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Charge),
                minimum: 3,
                skip: 1,
            },
            Instruction::LoseGame(PlayerSet::EnchantedPlayer),
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn judgment_uses_the_actual_enchanted_player_and_last_counters_when_the_curse_departs() {
    let card = Card::from_name("Grievous Wound").unwrap();
    let _rules = fixture_rules::activate(&[(card, &JUDGE)]);
    let p = Player::P0;
    for player in [p, p.other()] {
        for (count, depart, loses) in [(2, false, true), (2, true, false), (3, true, true)] {
            let mut g = scenario(p);
            let curse = spawn(&mut g, p, card, Zone::Hand);
            cast(&mut g, curse, Some(Target::Player(player)));
            settle(&mut g);
            g.add_counter(curse, CounterKind::Charge, count);
            assert!(g.queue_trigger(&g.object_view(curse), 0));
            g.prepare_triggers();
            if depart {
                g.move_object(curse, Zone::Hand);
            }
            settle(&mut g);
            assert_eq!(
                g.outcome(),
                loses.then_some(Outcome::Winner(player.other()))
            );
        }
    }
}

const FRONT_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPlayer],
    }],
    ..CardRules::EMPTY
};
const BACK_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EnchantedPlayerCreaturesEnterTapped],
    }],
    ..CardRules::EMPTY
};
#[test]
fn death_returns_only_the_exact_aura_to_its_trigger_controller_and_taps_the_enchanted_players_creatures()
 {
    let front = Card::from_name("Blanchwood Armor").unwrap();
    let back = Card::from_name("Grievous Wound").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT_AURA), (back, &BACK_AURA)]);
    rules.pair_faces(front, back);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let aura = spawn(&mut g, p, front, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    g.record_control(g.object_ref(aura), p.other(), None);
    g.move_object(bear, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    let target = Action::ChooseTarget {
        target: Target::Player(p),
    };
    assert!(g.legal_actions().contains(&target));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut g, target);
    let mut stale = g.clone();
    stale.move_object(aura, Zone::Hand);
    stale.move_object(aura, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(aura).zone, Zone::Graveyard);
    settle(&mut g);
    let curse = g.object_view(aura);
    assert_eq!(
        (
            curse.card,
            curse.owner,
            curse.controller,
            curse.attached_to_player
        ),
        (back, p, p.other(), Some(p))
    );
    g.record_control(g.object_ref(aura), p, None);
    for owner in [p, p.other()] {
        let id = spawn(&mut g, owner, Card::GoblinPiker, Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        assert_eq!(g.object_view(id).tapped, owner == p);
    }
}

const EGG: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                own_turn: false,
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    source_only: true,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleNextEndStepWithDepartedSource { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedObjectsTransformed],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn sacrificed_source_returns_under_its_owner_from_its_exact_public_destination_at_next_end_step() {
    let front = Card::GrizzlyBears;
    let back = Card::GoblinPiker;
    let rules = fixture_rules::activate(&[(front, &EGG)]);
    rules.pair_faces(front, back);
    for exile in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        if exile {
            put(&mut g, p.other(), "Leyline of the Void", Zone::Battlefield);
        }
        let egg = spawn(&mut g, p, front, Zone::Battlefield);
        g.record_control(g.object_ref(egg), p.other(), None);
        g.sacrifice_batch(&[(p.other(), egg)]);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            g.object_view(egg).zone,
            if exile { Zone::Exile } else { Zone::Graveyard }
        );
        let mut stale = g.clone();
        let destination = stale.object_view(egg).zone;
        stale.move_object(egg, Zone::Hand);
        stale.move_object(egg, destination);
        for branch in [&mut stale, &mut g] {
            branch.begin_step(Step::End);
            branch.give_priority();
            branch.prepare_triggers();
            settle(branch);
        }
        assert_eq!(stale.object_view(egg).zone, destination);
        let result = g.object_view(egg);
        assert_eq!(
            (result.zone, result.card, result.controller),
            (Zone::Battlefield, back, p)
        );
    }
}

#[test]
fn a_sacrificed_modal_double_faced_copy_returns_on_its_own_permanent_back() {
    let p = Player::P1;
    let template = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(template, &EGG)]);
    let mut g = scenario(p);
    let donor = spawn(&mut g, p, template, Zone::Battlefield);
    let physical = put(&mut g, p, "Tony Stark", Zone::Battlefield);
    let original = g.object_ref(physical);
    g.apply_temporary_copy(
        original,
        g.copiable_recipe(g.object_ref(donor)),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(g.object_view(physical).card, template);
    g.sacrifice_batch(&[(p, physical)]);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(
        g.object_view(physical).card,
        Card::from_name("Tony Stark").unwrap()
    );
    assert_eq!(g.object_view(physical).zone, Zone::Graveyard);
    g.begin_step(Step::End);
    g.give_priority();
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(physical).zone, Zone::Battlefield);
    assert_eq!(
        g.object_view(physical).card,
        Card::from_name("The Invincible Iron Man").unwrap()
    );
    assert_ne!(g.object_ref(physical), original);
    assert_eq!(g.object_view(donor).card, template);
}

#[test]
fn a_copied_radiant_grace_returns_its_physical_back_only_if_it_can_enter_for_a_player() {
    let p = Player::P0;
    for (front, expected_back) in [
        ("Dire Flail", Some("Dire Blunderbuss")),
        ("Kindly Ancestor", None),
    ] {
        let mut g = scenario(p);
        let donor_bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let donor = put(&mut g, p, "Radiant Grace", Zone::Hand);
        cast(&mut g, donor, Some(Target::Card(donor_bearer)));
        settle(&mut g);

        let physical = put(&mut g, p, front, Zone::Battlefield);
        let original = g.object_ref(physical);
        g.apply_temporary_copy(
            original,
            g.copiable_recipe(g.object_ref(donor)),
            CopyDeadline::EndOfTurn,
        );
        let recipient = g.object_ref(bearer);
        assert!(g.battlefield_aura_can_enchant(physical, recipient));
        g.commit_equipment_attachment(original, recipient, true);

        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(bearer)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.object_view(bearer).zone, Zone::Graveyard);
        let departed = g.object_ref(physical);
        assert_ne!(departed, original);
        assert_eq!(g.object_view(physical).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(physical).card,
            Card::from_name(front).unwrap()
        );

        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        settle(&mut g);
        let result = g.object_view(physical);
        if let Some(back) = expected_back {
            assert_eq!(
                (result.zone, result.card),
                (Zone::Battlefield, Card::from_name(back).unwrap())
            );
            assert_ne!(g.object_ref(physical), departed);
        } else {
            // Ancestor's Embrace has enchant creature, so it cannot enter attached to a player.
            assert_eq!(
                (result.zone, result.card),
                (Zone::Graveyard, Card::from_name(front).unwrap())
            );
            assert_eq!(g.object_ref(physical), departed);
        }
        assert_eq!(
            (result.attached_to, result.attached_to_player),
            (None, None)
        );
        assert_eq!(
            g.object_view(donor).attached_to,
            Some(g.object_ref(donor_bearer))
        );
    }
}
