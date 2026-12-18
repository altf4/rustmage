//! A land's target acquisition creates an independent, untargeted fight trigger.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: one(TargetRule::Creature),
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const LISTENER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherCreatureTargetedByControlledLandAbility {
            name: "Forest",
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceCanFightEventCreature { skip: 1 },
            Instruction::FightEventCreature,
        ],
    }],
    ..CardRules::EMPTY
};

fn activate(g: &mut Game, card: CardId, target: CardId) {
    if g.actor() != Some(g.object_view(card).controller) {
        act(g, Action::Pass);
    }
    branch(
        g,
        Action::Activate {
            card,
            ability: 0,
            target: Some(Target::Card(target)),
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn only_abilities_of_the_controlled_named_land_watching_another_creature_offer_a_fight() {
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &LISTENER),
        (Card::Forest, &LAND),
        (Card::from_name("Island").unwrap(), &LAND),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let listener = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let different = put(&mut g, p, "Island", Zone::Battlefield);
    for (source, target) in [(land, listener), (foreign, other), (different, other)] {
        let mut child = g.clone();
        activate(&mut child, source, target);
        assert_eq!(child.state.stack.len(), 1);
        settle(&mut child);
    }
    activate(&mut g, land, other);
    assert_eq!(g.state.stack.len(), 2);
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.source.unwrap().id, listener);
    assert!(trigger.targets.is_empty());
    assert_eq!(
        trigger.event_object.as_ref().unwrap().object,
        g.object_ref(other)
    );

    // Changing zones before resolution invalidates either operand, without retargeting.
    for id in [listener, other] {
        let mut child = g.clone();
        child.move_object(id, Zone::Exile);
        child.move_object(id, Zone::Battlefield);
        settle(&mut child);
        assert_eq!(child.object_view(other).zone, Zone::Battlefield);
        assert_eq!(child.object_view(listener).damage, 0);
    }

    let mut declined = g.clone();
    act(&mut declined, Action::Pass);
    act(&mut declined, Action::Pass);
    branch(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(other).zone, Zone::Battlefield);
    assert_eq!(declined.hand_count(p), 1);
    // Only the spell or ability that first acquired the target is affected by hexproof.
    g.move_object(land, Zone::Graveyard);
    g.state.objects[other as usize].gained_keywords = Keywords::HEXPROOF;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Graveyard);
    assert_eq!(g.object_view(listener).damage, 2);
    assert_eq!(g.hand_count(p), 0);
}
