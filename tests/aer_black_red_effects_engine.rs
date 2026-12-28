//! Aether Revolt effects using exact zone receipts and resolution choices.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const ARTIFACT_RETURN: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 16,
            relation: CastRelation::You,
            nontoken: true,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[
            Instruction::MayForPlayer {
                player: PlayerSet::Targeted,
                skip: 2,
            },
            Instruction::Damage(3),
            Instruction::Skip(1),
            Instruction::ReturnEventCardToHand,
        ],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn cast_artifact_sweep(game: &mut Game, sweep: CardId) {
    act(game, Action::AnnounceCast { card: sweep });
    act(game, Action::ChooseMode { mode: 1 });
    pay(game);
    pass_pair(game);
}

#[test]
fn artifact_return_uses_actual_graveyard_owner_and_the_opponents_damage_option() {
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ARTIFACT_RETURN)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, provider, Zone::Battlefield);
    let own = put(&mut game, P, "Gingerbrute", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Gingerbrute", Zone::Battlefield);
    let decoy = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let token = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(5487),
        Zone::Battlefield,
    );
    let switch = put(&mut game, P, "Switcheroo", Zone::Hand);
    let sweep = put(&mut game, P, "Cleansing Nova", Zone::Hand);
    let prevent = put(&mut game, Q, "Safe Passage", Zone::Hand);
    let exile = put(&mut game, Q, "Scarab Feast", Zone::Hand);

    announce(
        &mut game,
        switch,
        &[Target::Card(own), Target::Card(foreign)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, Q);
    assert_eq!(game.object_view(foreign).controller, P);
    cast_artifact_sweep(&mut game, sweep);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(token));
    let invalid = Action::ChooseTarget {
        target: Target::Player(P),
    };
    reject(&mut game, invalid);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    assert_eq!(
        game.state.stack.len(),
        1,
        "only the actual owner's nontoken artifact triggers"
    );

    let mut deny = game.clone();
    act(&mut deny, Action::Pass);
    cast(&mut deny, prevent, None);
    pass_pair(&mut deny);
    pass_pair(&mut deny);
    assert_eq!(deny.actor(), Some(Q));
    act(&mut deny, Action::ChooseOptional { accept: true });
    assert_eq!(deny.state.players[Q.index()].life, 20);
    assert_eq!(deny.object_view(own).zone, Zone::Graveyard);

    let mut stale = game.clone();
    act(&mut stale, Action::Pass);
    cast(&mut stale, exile, Some(Target::Card(own)));
    pass_pair(&mut stale);
    assert_eq!(stale.object_view(own).zone, Zone::Exile);
    pass_pair(&mut stale);
    act(&mut stale, Action::ChooseOptional { accept: false });
    assert_eq!(stale.object_view(own).zone, Zone::Exile);
    assert_eq!(stale.object_view(decoy).zone, Zone::Graveyard);

    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let mut accept = game.clone();
    act(&mut accept, Action::ChooseOptional { accept: true });
    assert_eq!(accept.state.players[Q.index()].life, 17);
    assert_eq!(accept.object_view(own).zone, Zone::Graveyard);
    let action = Action::ChooseOptional { accept: false };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, action);
    indexed.apply_index(Q, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[Q.index()].life, 20);
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(decoy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn artifact_return_does_not_trigger_from_a_replaced_graveyard_destination() {
    let provider = Card::from_name("Glorious Anthem").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &ARTIFACT_RETURN)]);
    let mut game = scenario(P);
    spawn(&mut game, P, provider, Zone::Battlefield);
    put(&mut game, Q, "Rest in Peace", Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Bow", Zone::Battlefield);
    let destroy = put(&mut game, P, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(artifact)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(game.state.stack.is_empty());
}
