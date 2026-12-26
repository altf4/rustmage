//! Count simultaneous hand returns from pre-departure types and observers.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::NoncreaturePermanentsReturnedToHand,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn grouped_hand_returns_use_predeparture_types_and_once_per_incarnation() {
    let p = Player::P1;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH)]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Gingerbrute", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Island", Zone::Battlefield);
    let second = put(&mut game, p, "Forest", Zone::Battlefield);
    game.move_object(creature, Zone::Hand);
    let wrong_origin = put(&mut game, p, "Mountain", Zone::Graveyard);
    game.move_object(wrong_origin, Zone::Hand);
    assert!(game.state.pending_triggers.is_empty());

    let mut simultaneous = game.clone();
    let events = simultaneous.move_objects_raw(&[source, first, second], Zone::Hand);
    simultaneous.finish_zone_events(&events, &[]);
    assert_eq!(simultaneous.state.pending_triggers.len(), 1);
    assert_eq!(simultaneous.state.pending_triggers[0].controller, p);
    assert_eq!(simultaneous.object_view(source).zone, Zone::Hand);
    assert!(game.on_battlefield(source));

    game.move_object(first, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(second, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(source, Zone::Hand);
    game.move_object(source, Zone::Battlefield);
    let last = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    game.move_object(last, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 2);
}

const PORTAL: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::OwnTurn,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        program: &[Instruction::ReturnTargetAndAttachedAurasToHand],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn target_and_current_auras_return_in_one_hand_event() {
    let portal_card = Card::from_name("Relic of Legends").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCH), (portal_card, &PORTAL)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(p);
    let portal = spawn(&mut game, p, portal_card, Zone::Battlefield);
    let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let reserve = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, p, "Ethereal Armor", Zone::Battlefield);
    let opposing = put(&mut game, opponent, "Pacifism", Zone::Battlefield);
    let moved = put(&mut game, opponent, "Pacifism", Zone::Battlefield);
    let equipment = put(&mut game, p, "Goldvein Pick", Zone::Battlefield);
    for aura in [own, moved] {
        game.state.objects[aura as usize].attached_to = Some(game.object_ref(bearer));
    }
    game.state.objects[opposing as usize].attached_to = Some(game.object_ref(reserve));
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(bearer)));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: portal,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    pay(&mut game);
    assert!(game.object_view(portal).tapped);
    // Freeze the Auras at resolution, including an opponent's newly attached Aura.
    game.state.objects[moved as usize].attached_to = Some(game.object_ref(reserve));
    game.state.objects[opposing as usize].attached_to = Some(game.object_ref(bearer));

    let mut lost_control = game.clone();
    lost_control.change_controller(lost_control.object_ref(bearer), opponent);
    settle(&mut lost_control);
    assert!(lost_control.on_battlefield(bearer));
    assert!(lost_control.on_battlefield(own));
    assert!(lost_control.on_battlefield(opposing));
    assert_eq!(
        lost_control.state.players[p.index()].cards_drawn_this_turn,
        0
    );

    settle(&mut game);
    for (card, owner) in [(bearer, p), (own, p), (opposing, opponent)] {
        let result = game.object_view(card);
        assert_eq!(result.zone, Zone::Hand);
        assert_eq!(result.owner, owner);
        assert!(
            game.observe(owner.other())
                .known_hand
                .contains(&game.object_ref(card))
        );
    }
    assert_eq!(
        game.object_view(moved).attached_to,
        Some(game.object_ref(reserve))
    );
    assert!(game.on_battlefield(equipment));
    assert!(game.object_view(equipment).attached_to.is_none());
    // Only a simultaneous return keeps the departing bear in the observer set.
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}
