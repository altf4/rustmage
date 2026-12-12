use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            own_turn: false,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: false },
        })),
        program: &[
            Instruction::MayOncePerAbilityEachTurn { skip: 2 },
            Instruction::RecordOncePerTurn,
            Instruction::ReturnToBattlefieldTapped,
        ],
    }],
    ..CardRules::EMPTY
};

fn choose_graveyard_target(game: &mut Game, card: CardId) {
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn two_pending_uses_can_decline_but_only_one_can_return_a_creature() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Candy Trail").unwrap(), &RULES)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let second = put(&mut game, player, "Inspiring Overseer", Zone::Graveyard);
    let equal = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let a = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let b = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.sacrifice_batch(&[(player, a), (player, b)]);
    game.prepare_triggers();
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(equal),
        },
    );
    choose_graveyard_target(&mut game, first);
    choose_graveyard_target(&mut game, second);
    assert_eq!(game.state.stack.len(), 2);

    pass_pair(&mut game);
    assert!(matches!(game.state.pending, Pending::EffectOptional { .. }));
    let before_choice = game.snapshot();
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    pass_pair(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: true });
    assert!(decline.object_view(first).tapped);
    assert_eq!(decline.object_view(first).zone, Zone::Battlefield);
    assert_eq!(decline.object_view(second).zone, Zone::Graveyard);

    let accept = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == accept)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, accept.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert!(game.object_view(second).tapped);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);

    let opponent = player.other();
    game.record_control(game.object_ref(provider), opponent, None);
    let donor = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
    game.sacrifice_batch(&[(opponent, donor)]);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    assert!(game.state.pending_triggers.is_empty());

    game.restore(&before_choice).unwrap();
    act(&mut game, accept);
    assert_eq!(game.snapshot(), indexed.snapshot());
}
