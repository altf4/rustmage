use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCH: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Threshold {
                value: StepValue::ControlledCreaturesWithKeyword(Keywords::DECAYED),
                minimum: None,
                maximum: Some(0),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
const DECAYED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::DECAYED,
    ..CardRules::EMPTY
};
const BRANCH_ON_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRemember {
                amount: AmountValue::Fixed(2),
                record: DamageRecord::Players,
            },
            Instruction::IfDealtDamageToPlayer { skip: 1 },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn end_step_keyword_counts_controlled_creatures_at_the_event_and_on_resolution() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &WATCH), (Card::GrizzlyBears, &DECAYED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mut absent = g.clone();
    put(&mut absent, p, "Grizzly Bears", Zone::Battlefield);
    absent.begin_step(Step::End);
    absent.prepare_triggers();
    assert!(absent.state.stack.is_empty());
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut response = g.clone();
    put(&mut response, p, "Grizzly Bears", Zone::Battlefield);
    settle(&mut response);
    assert_eq!(response.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
}
#[test]
fn flashback_count_uses_owner_face_up_and_current_exile_incarnations() {
    let mut g = scenario(Player::P1);
    let p = Player::P1;
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let source = g.object_ref(source);
    let first = put(&mut g, p, "Think Twice", Zone::Exile);
    let hidden = put(&mut g, p, "Think Twice", Zone::Exile);
    put(&mut g, p.other(), "Think Twice", Zone::Exile);
    put(&mut g, p, "Think Twice", Zone::Graveyard);
    put(&mut g, p, "Shock", Zone::Exile);
    g.remember_face_down_exile(g.object_ref(hidden), 1 << p.index(), None);
    assert_eq!(
        g.stat_value(StatValue::OwnedExileCardsWithFlashback, source, p),
        1
    );
    let snapshot = g.snapshot();
    g.move_object(first, Zone::Hand);
    assert_eq!(
        g.stat_value(StatValue::OwnedExileCardsWithFlashback, source, p),
        0
    );
    g.restore(&snapshot).unwrap();
    assert_eq!(
        g.stat_value(StatValue::OwnedExileCardsWithFlashback, source, p),
        1
    );
}
#[test]
fn positive_damage_branch_follows_actual_recipient_after_redirection() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BRANCH_ON_DAMAGE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    let mut recipient = g.clone();
    cast(&mut recipient, shock, Some(Target::Player(p.other())));
    settle(&mut recipient);
    assert_eq!(
        (
            recipient.state.players[p.index()].life,
            recipient.state.players[p.other().index()].life
        ),
        (23, 18)
    );
    let redirect = put(&mut g, p.other(), "Ancient Adamantoise", Zone::Battlefield);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(g.object_view(redirect).damage, 2);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (20, 20)
    );
}
