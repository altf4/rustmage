use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SWORD: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::AttachedToSource,
                ..DepartureRule::CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(2),
                Instruction::ChangeForm {
                    subject: Subject::Source,
                    mode: AnimationTypeMode::AddCreatureWithoutEquipment,
                    spec: &AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                        base: Some((2, 1)),
                        keywords: Keywords::FLYING,
                        duration: AnimationDuration::Permanent,
                    },
                    colors: None,
                    base_size: None,
                },
                Instruction::GrantSourcePermanentTrigger(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        },
    ],
    ..CardRules::EMPTY
};

const STAFF: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                kinds: 16,
                other: true,
                ..ObjectTarget::YOURS
            }),
            predicate: &TargetPredicate::Nontoken,
        })),
        program: &[Instruction::AnimateArtifactTargetsWhileSourceTapped { base: (4, 4) }],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_dying_bearer_offers_the_exact_equipment_a_permanent_form_and_its_own_ward() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(equipment, &SWORD)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let sword = spawn(&mut g, player, equipment, Zone::Battlefield);
        let bearer = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let new_bearer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(bearer)));
        let mut targeted = g.clone();
        act(&mut targeted, Action::Pass);
        let bounce = put(&mut targeted, player.other(), "Unsummon", Zone::Hand);
        cast(&mut targeted, bounce, Some(Target::Card(bearer)));
        assert_eq!(targeted.state.stack.len(), 1);
        assert!(targeted.state.pending_triggers.is_empty());

        let removal = put(&mut g, player, "Murder", Zone::Hand);
        cast(&mut g, removal, Some(Target::Card(bearer)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.object_view(bearer).zone, Zone::Graveyard);
        assert_eq!(g.state.stack.len(), 1);
        assert!(g.attach_equipment(g.object_ref(sword), g.object_ref(new_bearer)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let mut declined = g.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert!(declined.has_subtype(sword, "Equipment"));
        assert!(!declined.is_creature(sword));
        assert_eq!(
            declined.object_view(sword).attached_to,
            Some(declined.object_ref(new_bearer))
        );

        act(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        let mut next_turn = g.clone();
        next_turn.finish_cleanup();
        let view = next_turn.object_view(sword);
        assert_eq!((view.kinds, view.power, view.toughness), (17, 2, 1));
        assert!(view.has_subtype("Construct") && view.keywords.contains(Keywords::FLYING));
        assert!(!view.has_subtype("Equipment"));
        assert_eq!(view.attached_to, None);
        act(&mut g, Action::Pass);
        let bounce = put(&mut g, player.other(), "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(sword)));
        assert_eq!(g.state.stack.len(), 2);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(
            g.observe(player.other())
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            1
        );
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut g);
        g.move_object(sword, Zone::Battlefield);
        assert!(g.has_subtype(sword, "Equipment"));
        assert!(!g.is_creature(sword));
    }
}

#[test]
fn artifact_animation_keeps_color_and_other_subtypes_until_its_source_first_untaps_or_phases() {
    let artifact = Card::from_name("Short Bow").unwrap();
    let _fixture = fixture_rules::activate(&[(artifact, &STAFF)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let staff = spawn(&mut g, player, artifact, Zone::Battlefield);
        let target = put(&mut g, player, "Mask of Griselbrand", Zone::Battlefield);
        let opposing = put(
            &mut g,
            player.other(),
            "Mask of Griselbrand",
            Zone::Battlefield,
        );
        act(
            &mut g,
            Action::AnnounceActivate {
                card: staff,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        for illegal in [staff, opposing] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(illegal),
                },
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut g);
        assert!(g.object_view(staff).tapped);
        for before in [true, false] {
            for phase in [true, false] {
                let mut branch = g.clone();
                if !before {
                    settle(&mut branch);
                    let result = branch.object_view(target);
                    assert_eq!(
                        (result.kinds, result.colors, result.power, result.toughness),
                        (17, 4, 4, 4)
                    );
                    assert!(result.has_subtype("Equipment"));
                    branch.finish_cleanup();
                    assert!(branch.is_creature(target));
                }
                if phase {
                    branch.phase_out_batch(&[staff]);
                    branch.phase_in_for_untap(player);
                } else {
                    branch.untap_objects(&[staff], untap_rules::UntapCause::Effect);
                    branch.tap_objects(&[staff]);
                }
                assert!(branch.object_view(staff).tapped);
                settle(&mut branch);
                assert!(!branch.is_creature(target));
                assert_eq!(branch.object_view(target).colors, 4);
            }
        }
    }
}
