//! Both players reveal from counts frozen before a single simultaneous entry.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DEPLOY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealEachTopForNonlandPermanents],
    ),
    ..CardRules::EMPTY
};
const WATCH_OPPONENT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Opponent,
            other: true,
            predicate: EntryPredicate::kinds(1),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
fn empty_library(game: &mut Game, player: Player) {
    while let Some(id) = game.state.players[player.index()].library.last().copied() {
        game.move_object(id, Zone::Hand);
    }
}

#[test]
fn opposing_watchers_enter_together_and_rest_uses_the_new_battlefield() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &WATCH_OPPONENT),
        (Card::Divination, &DEPLOY),
    ]);
    for player in [Player::P0, Player::P1] {
        let opp = player.other();
        let mut game = scenario(player);
        let clue = Card::from_catalogue_id(5296);
        game.create_tokens(player, clue, 3, false);
        game.create_tokens(opp, clue, 4, false);
        put(&mut game, player, "Forest", Zone::Battlefield);
        empty_library(&mut game, opp);
        let retained = put(&mut game, player, "Island", Zone::Library);
        let land = put(&mut game, player, "Swamp", Zone::Library);
        let rest = put(&mut game, player, "Shock", Zone::Library);
        let a = put(&mut game, player, "Hill Giant", Zone::Library);
        let b = put(&mut game, opp, "Hill Giant", Zone::Library);
        let replacement = put(&mut game, opp, "Rest in Peace", Zone::Library);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(retained).zone, Zone::Library);
        for id in [land, a, b, replacement] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        }
        // The new Rest in Peace replaces the second move before its own ETB resolves.
        assert_eq!(game.object_view(rest).zone, Zone::Exile);
        while game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PutTrigger { .. }))
        {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[opp.index()].life, 21);
    }
}

#[test]
fn an_aura_can_attach_only_to_a_permanent_already_on_the_battlefield() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &DEPLOY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_tokens(player, Card::from_catalogue_id(5296), 2, false);
    let aura = put(&mut game, player, "Pacifism", Zone::Library);
    let giant = put(&mut game, player, "Hill Giant", Zone::Library);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    let mut no_recipient = game.clone();
    settle(&mut no_recipient);
    assert_eq!(no_recipient.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(no_recipient.object_view(giant).zone, Zone::Battlefield);

    let old = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::AuraEntry { .. }));
    let observer = game.observe(player.other());
    assert!(observer.revealed_library_batch.iter().any(|v| v.id == aura));
    assert!(
        observer
            .revealed_library_batch
            .iter()
            .any(|v| v.id == giant)
    );
    let bad = Action::ChooseAuraAttachment {
        object: game.object_ref(giant),
    };
    reject(&mut game, bad);
    let before = game.snapshot();
    let good = Action::ChooseAuraAttachment {
        object: game.object_ref(old),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &good)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, good);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    let alternative = Action::ChooseAuraAttachment {
        object: indexed.object_ref(second),
    };
    act(&mut indexed, alternative);
    settle(&mut indexed);
    assert_eq!(
        indexed.object_view(aura).attached_to,
        Some(indexed.object_ref(second))
    );
    assert!(indexed.observe(player).revealed_library_batch.is_empty());
}
