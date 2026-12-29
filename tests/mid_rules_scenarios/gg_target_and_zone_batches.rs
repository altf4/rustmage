use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::permanent(
            16 | 32,
            TargetRelation::DefendingPlayer,
        )),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};

#[test]
fn defending_permanent_can_be_a_noncreature_and_must_still_have_the_defender_as_controller() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &ATTACKER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mine = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let wrong_kind = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.begin_step(Step::BeginCombat);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    let choose_target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    reject(&mut g, choose_target(mine));
    reject(&mut g, choose_target(wrong_kind));
    act(&mut g, choose_target(enemy));
    let start = g.snapshot();
    g.record_control(g.object_ref(enemy), p, None);
    settle(&mut g);
    assert!(g.on_battlefield(enemy));
    g.restore(&start).unwrap();
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
}

const REORIENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::UntapOwnAndTapOtherTargets],
    ),
    ..CardRules::EMPTY
};
const TAP_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreaturesBecomeTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn target_groups_recheck_control_and_opponents_receive_one_simultaneous_tap_event() {
    let _r = fixture_rules::activate(&[(Card::Shock, &REORIENT), (Card::HillGiant, &TAP_OBSERVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.objects[own as usize].tapped = true;
    let a = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let before = g.snapshot();
    let life = g.state.players[p.other().index()].life;
    for (second, third) in [(a, b), (b, b)] {
        g.restore(&before).unwrap();
        announce(
            &mut g,
            spell,
            &[Target::Card(own), Target::Card(second), Target::Card(third)],
        );
        g.record_control(g.object_ref(own), p, None);
        settle(&mut g);
        assert!(!g.object_view(own).tapped);
        assert!(g.object_view(b).tapped);
        assert_eq!(g.object_view(a).tapped, second == a);
        assert_eq!(g.state.players[p.other().index()].life, life + 1);
    }
}

const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnGraveyardKindsToHand(
            1 | 2 | 16 | 32 | 64 | 256,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn one_graveyard_batch_returns_all_permanent_kinds_including_battle_and_land() {
    let _r = fixture_rules::activate(&[(Card::Shock, &RECOVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Ark of Hunger", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let battle = put(&mut g, p, "@fixture/siege-front", Zone::Graveyard);
    let instant = put(&mut g, p, "Opt", Zone::Graveyard);
    let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let life = g.state.players[p.index()].life;
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(battle).zone, Zone::Hand);
    assert_eq!(g.object_view(instant).zone, Zone::Graveyard);
    assert_eq!(g.object_view(opposing).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, life + 1);
}
