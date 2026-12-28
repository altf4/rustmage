//! The source-linked return and the separate casting permission share one exile receipt.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const HOSTAGE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 16,
            relation: -1,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::ExileUntilSourceLeavesRememberResult,
            Instruction::GrantExiledResultAnyTypeCastWhileExiled,
        ],
    }],
    ..CardRules::EMPTY
};

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn source_linked_exile_grants_casting_only_for_the_exact_physical_arrival() {
    let definition = Card::from_name("Ravenous Chupacabra").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &HOSTAGE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hostage_taker = spawn(&mut game, player, definition, Zone::Hand);
    let artifact_land = put(&mut game, opponent, "Treasure Vault", Zone::Battlefield);
    let pirate = put(&mut game, opponent, "Brazen Freebooter", Zone::Battlefield);
    let unrelated = put(&mut game, opponent, "Brazen Freebooter", Zone::Exile);
    let disperse = put(&mut game, player, "Disperse", Zone::Hand);
    cast(&mut game, hostage_taker, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(!game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(hostage_taker),
    }));

    let mut exiled_land = game.clone();
    target(&mut exiled_land, artifact_land);
    settle(&mut exiled_land);
    assert_eq!(exiled_land.object_view(artifact_land).zone, Zone::Exile);
    reject(
        &mut exiled_land,
        Action::PlayLand {
            card: artifact_land,
        },
    );

    target(&mut game, pirate);
    let mut early_departure = game.clone();
    cast(
        &mut early_departure,
        disperse,
        Some(Target::Card(hostage_taker)),
    );
    settle(&mut early_departure);
    assert_eq!(early_departure.object_view(pirate).zone, Zone::Battlefield);
    assert!(early_departure.observe(player).exile_permissions.is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Exile);
    let exact = game.object_ref(pirate);
    assert!(
        game.observe(player)
            .exile_permissions
            .iter()
            .any(|permission| {
                permission.player == player
                    && permission.object == exact
                    && permission.expiry == ExilePlayExpiry::WhileExiled
                    && permission.cast_only
                    && permission.spend_any_mana
            })
    );

    let mut returned = game.clone();
    cast(&mut returned, disperse, Some(Target::Card(hostage_taker)));
    settle(&mut returned);
    assert_eq!(returned.object_view(pirate).zone, Zone::Battlefield);
    assert_eq!(returned.object_view(pirate).controller, opponent);
    assert_ne!(returned.object_ref(pirate), exact);
    assert!(returned.observe(player).exile_permissions.is_empty());

    game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
    reject(&mut game, Action::AnnounceExile { card: unrelated });
    act(&mut game, Action::AnnounceExile { card: pirate });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(pirate).zone, Zone::Battlefield);
    assert_eq!(game.object_view(pirate).controller, player);
    assert_eq!(game.object_view(pirate).owner, opponent);
    assert_ne!(game.object_ref(pirate), exact);
}
