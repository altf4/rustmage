use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        enchant_player: true,
        as_transform: Some(AsTransformEffect::AttachToPlayer),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::EnchantedPlayerTurn,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                guard: StepGuard::Always,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLife(
            PlayerSet::EventPlayer,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::BecomeDayNight(DayNight::Day),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    let front = Card::from_name("Grievous Wound").unwrap();
    let guard = fixture_rules::activate(&[
        (front, &FRONT),
        (Card::HillGiant, &BACK),
        (Card::from_name("Opt").unwrap(), &DAY),
    ]);
    guard.pair_faces(front, Card::HillGiant);
    guard
}
#[test]
fn a_daybound_aura_cast_at_night_still_targets_and_its_day_transform_chooses_without_targeting_or_priority()
 {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.become_day_night(DayNight::Night);
    let curse = put(&mut g, p, "Grievous Wound", Zone::Hand);
    cast(&mut g, curse, Some(Target::Player(p)));
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(curse).card,
            g.object_view(curse).attached_to_player
        ),
        (Card::HillGiant, None)
    );
    put(&mut g, p.other(), "Crystal Barricade", Zone::Battlefield);
    let day = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, day, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.observe(p.other()).as_transform, Some(g.object_ref(curse)));
    reject(&mut g, Action::Pass);
    assert_eq!(g.state.players[p.index()].life, 20);
    let before = g.snapshot();
    let mut branch = g.clone();
    let choice = Action::ChooseAuraPlayerAttachment { player: p.other() };
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &choice)
        .unwrap();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, choice.clone());
    assert_eq!(branch.snapshot(), g.snapshot());
    g.restore(&before).unwrap();
    act(&mut g, Action::ChooseAuraPlayerAttachment { player: p });
    assert_eq!(g.object_view(curse).attached_to_player, Some(p));
    assert_eq!(
        branch.object_view(curse).attached_to_player,
        Some(p.other())
    );
    assert_eq!(g.state.players[p.index()].life, 22);
    g.become_day_night(DayNight::Night);
    g.state_based_actions();
    assert_eq!(g.object_view(curse).attached_to_player, None);
}
#[test]
fn day_during_untap_finishes_its_attachment_before_the_enchanted_players_upkeep() {
    let _rules = fixture();
    let p = Player::P1;
    let mut g = scenario(p);
    g.become_day_night(DayNight::Night);
    let curse = put(&mut g, p.other(), "Grievous Wound", Zone::Hand);
    g.move_object(curse, Zone::Battlefield);
    assert_eq!(g.object_view(curse).card, Card::HillGiant);
    g.begin_turn_after(Some(2));
    assert_eq!(g.state.step, Step::Untap);
    assert!(g.advance_transform_choices());
    let mut branch = g.clone();
    act(&mut g, Action::ChooseAuraPlayerAttachment { player: p });
    act(
        &mut branch,
        Action::ChooseAuraPlayerAttachment { player: p.other() },
    );
    assert_eq!(g.state.step, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert!(branch.state.stack.is_empty());
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 19);
}

#[test]
fn an_entry_choice_finishes_before_the_attaching_transform_and_following_instruction() {
    const RETURNING: CardRules = CardRules {
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            cost: ActivationCost::ZERO,
            guard: ActivationGuard::Always,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnGraveyardSourceTransformed,
                Instruction::gain_life(4),
            ],
        }],
        ..FRONT
    };
    const CHOOSING: CardRules = CardRules {
        extras: &CardExtras {
            bound_face: Some(DayNight::Night),
            entry_choice: Some(EntryChoiceKind::NumberRange {
                minimum: 1,
                maximum: 2,
            }),
            ..CardExtras::EMPTY
        },
        ..BACK
    };
    let front = Card::from_name("Grievous Wound").unwrap();
    let f = fixture_rules::activate(&[(front, &RETURNING), (Card::HillGiant, &CHOOSING)]);
    f.pair_faces(front, Card::HillGiant);
    let p = Player::P0;
    let mut g = scenario(p);
    g.become_day_night(DayNight::Day);
    let curse = spawn(&mut g, p, front, Zone::Graveyard);
    choose(
        &mut g,
        |a| matches!(a, Action::Activate {card, ability: 0,..} if *card == curse),
    );
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Number(1),
        },
    );
    assert_eq!(g.observe(p).as_transform, Some(g.object_ref(curse)));
    assert_eq!(g.state.players[p.index()].life, 20);
    reject(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseAuraPlayerAttachment { player: p.other() },
    );
    assert_eq!(g.state.players[p.index()].life, 24);
    assert_eq!(g.object_view(curse).attached_to_player, Some(p.other()));
}
