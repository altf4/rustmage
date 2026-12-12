use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CORE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 5,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileSourceAndOtherPermanents {
                    count: 4,
                    all_kinds: 1 | 16,
                    or_subtype: "Vehicle",
                },
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    other: true,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    source_only: false,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: Card::DrakeToken,
                amount: AmountValue::Fixed(1),
                tapped: false,
            },
            Instruction::DelayRememberedEntrantsLeaving { ability: 0 },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnPaidExiledPermanentsTapped],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_created_token_watches_the_paid_exile_group_and_returns_surviving_cards_to_their_owners() {
    let player = Player::P0;
    let vehicle = Card::from_name("Broadcast Rambler").unwrap();
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(vehicle, &CORE), (Card::Counterspell, &COUNTER)]);
    let mut game = scenario(player);
    let source = spawn(&mut game, player, vehicle, Zone::Battlefield);
    let artifact = put(&mut game, player, "Combat Courier", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Gingerbrute", Zone::Battlefield);
    game.change_controller(game.object_ref(foreign), player);
    let other_vehicle = put(&mut game, player, "Golden Argosy", Zone::Battlefield);
    let vanilla = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    let fourth = put(&mut game, player, "Spectrum Sentinel", Zone::Battlefield);
    act(&mut game, activate);
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        let costs = game.observe(player).cast_costs.unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(&mut game, Action::ChooseCastCost { clause });
    }
    for id in [source, vanilla] {
        let action = Action::ChooseAdditionalCost {
            object: game.object_ref(id),
        };
        reject(&mut game, action);
    }
    for id in [artifact, other_vehicle, fourth, foreign] {
        let action = Action::ChooseAdditionalCost {
            object: game.object_ref(id),
        };
        act(&mut game, action);
    }
    while game.state.announcing.is_some() {
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        } else {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
        }
    }
    for id in [source, artifact, other_vehicle, fourth, foreign] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let mut doubled = game.clone();
    put(&mut doubled, player, "Doubling Season", Zone::Battlefield);
    settle(&mut doubled);
    let tokens = (0..doubled.state.objects.len() as CardId)
        .filter(|&id| doubled.on_battlefield(id) && doubled.state.objects[id as usize].is_token())
        .collect::<Vec<_>>();
    assert_eq!(tokens.len(), 2);
    let watches = doubled.state.delayed_target_events.as_ref().unwrap();
    assert_eq!(watches.len(), 1);

    let mut simultaneous = doubled.clone();
    let sweeper = put(&mut simultaneous, player, "Day of Judgment", Zone::Hand);
    cast(&mut simultaneous, sweeper, None);
    act(&mut simultaneous, Action::Pass);
    act(&mut simultaneous, Action::Pass);
    assert!(tokens.iter().all(|&id| !simultaneous.on_battlefield(id)));
    assert_eq!(simultaneous.state.stack.len(), 1);
    assert!(simultaneous.state.delayed_target_events.is_none());
    settle(&mut simultaneous);
    for id in [artifact, fourth, other_vehicle, foreign] {
        assert!(simultaneous.on_battlefield(id) && simultaneous.object_view(id).tapped);
    }

    for first in 0..2 {
        let mut sequential = doubled.clone();
        let removal = put(&mut sequential, player, "Murder", Zone::Hand);
        cast(&mut sequential, removal, Some(Target::Card(tokens[first])));
        act(&mut sequential, Action::Pass);
        act(&mut sequential, Action::Pass);
        let trigger = sequential.state.stack.last().unwrap().id;
        assert!(sequential.state.delayed_target_events.is_none());
        let saved = sequential.snapshot();
        let mut resolves = sequential.clone();
        settle(&mut resolves);
        for id in [artifact, fourth, other_vehicle, foreign] {
            assert!(resolves.on_battlefield(id) && resolves.object_view(id).tapped);
        }
        resolves.restore(&saved).unwrap();
        assert_eq!(resolves.state.stack.last().unwrap().id, trigger);

        let counter = put(&mut sequential, player, "Counterspell", Zone::Hand);
        cast(&mut sequential, counter, Some(Target::Stack(trigger)));
        settle(&mut sequential);
        let removal = put(&mut sequential, player, "Murder", Zone::Hand);
        cast(
            &mut sequential,
            removal,
            Some(Target::Card(tokens[1 - first])),
        );
        act(&mut sequential, Action::Pass);
        act(&mut sequential, Action::Pass);
        assert!(sequential.state.stack.is_empty() && sequential.state.pending_triggers.is_empty());
        for id in [source, artifact, fourth, other_vehicle, foreign] {
            assert_eq!(sequential.object_view(id).zone, Zone::Exile);
        }
    }
    let mut countered = game.clone();
    let ability = countered.state.stack.last().unwrap().id;
    act(&mut countered, Action::Pass);
    let cancel = spawn(
        &mut countered,
        player.other(),
        Card::Counterspell,
        Zone::Hand,
    );
    cast(&mut countered, cancel, Some(Target::Stack(ability)));
    settle(&mut countered);
    assert!(
        !countered
            .state
            .objects
            .iter()
            .any(|obj| obj.zone == Zone::Battlefield && obj.is_token())
    );
    for id in [source, artifact, fourth, other_vehicle, foreign] {
        assert_eq!(countered.object_view(id).zone, Zone::Exile);
    }
    settle(&mut game);
    let token = (0..game.state.objects.len() as CardId)
        .find(|&id| game.on_battlefield(id) && game.state.objects[id as usize].is_token())
        .unwrap();
    game.move_object(fourth, Zone::Hand);
    game.move_object(fourth, Zone::Exile);
    let removal = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(token)));
    settle(&mut game);
    for id in [artifact, other_vehicle, foreign] {
        let view = game.object_view(id);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(view.controller, view.owner);
        assert!(view.tapped);
    }
    assert_eq!(game.object_view(fourth).zone, Zone::Exile);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
}
