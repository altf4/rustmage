//! Mandatory full-hand reveal, exclusion filtering, and exact linked return.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FREEBOOTER: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[
            Instruction::RevealTargetHandExileExceptKindsUntilSourceLeaves { excluded: 1 | 2 },
        ],
    }],
    ..CardRules::EMPTY
};
const HEXPROOF: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::PlayerHexproofThisTurn]),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target_hand(game: &mut Game, player: Player) -> CardId {
    let source = put(game, player, "Malakir Blood-Priest", Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    source
}

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

#[test]
fn public_hand_reveal_excludes_creatures_and_lands_and_returns_only_the_linked_card() {
    let carrier = Card::from_name("Malakir Blood-Priest").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &FREEBOOTER)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let land = put(&mut game, opponent, "Forest", Zone::Hand);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Hand);
        let artifact_creature = put(&mut game, opponent, "Solemn Simulacrum", Zone::Hand);
        let spell = put(&mut game, opponent, "Negate", Zone::Hand);
        let modal = put(
            &mut game,
            opponent,
            "Bala Ged Recovery // Bala Ged Sanctuary",
            Zone::Hand,
        );
        let unrelated = put(&mut game, player, "Forest", Zone::Battlefield);
        let hand = [land, creature, artifact_creature, spell, modal];

        let source = target_hand(&mut game, player);
        let source_ref = game.object_ref(source);
        for card in hand {
            assert!(
                !game
                    .observe(player)
                    .known_hand
                    .contains(&game.object_ref(card))
            );
        }
        pass_pair(&mut game);
        for viewer in [player, opponent] {
            let known = game.observe(viewer).known_hand;
            for card in hand {
                assert!(known.contains(&game.object_ref(card)));
            }
        }
        let choice = game.observe(player).hand_choice.unwrap();
        assert_eq!(choice.victim, Some(opponent));
        assert_eq!(choice.required, 1);
        assert!(!choice.optional);
        assert_eq!(
            choice.candidates,
            [game.object_ref(spell), game.object_ref(modal)]
        );
        reject(&mut game, Action::ChooseHandCard { object: None });
        for card in [land, creature, artifact_creature] {
            let invalid = select(&game, card);
            reject(&mut game, invalid);
        }

        let saved = game.snapshot();
        let choice = select(&game, spell);
        let mut reentered = game.clone();
        reentered.move_object(spell, Zone::Exile);
        reentered.move_object(spell, Zone::Hand);
        reject(&mut reentered, choice.clone());
        let new_incarnation = select(&reentered, spell);
        reject(&mut reentered, new_incarnation);

        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        let links = game.observe(opponent).exile_links;
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].source, source_ref);
        assert_eq!(links[0].exiled, game.object_ref(spell));
        assert_eq!(links[0].return_zone, Zone::Hand);

        indexed.restore(&saved).unwrap();
        let alternative = select(&indexed, modal);
        act(&mut indexed, alternative);
        settle(&mut indexed);
        assert_eq!(indexed.object_view(spell).zone, Zone::Hand);
        assert_eq!(indexed.object_view(modal).zone, Zone::Exile);

        game.phase_out_batch(&[source]);
        game.move_object(unrelated, Zone::Graveyard);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        game.phase_in_for_untap(player);
        assert_eq!(game.object_ref(source), source_ref);
        game.change_controller(source_ref, opponent);
        game.move_object(source, Zone::Graveyard);
        assert_eq!(game.object_view(spell).zone, Zone::Hand);
        assert_eq!(game.object_view(spell).owner, opponent);
        assert!(game.observe(opponent).exile_links.is_empty());
    }
}

#[test]
fn newly_protected_target_keeps_the_entire_hand_hidden() {
    let carrier = Card::from_name("Malakir Blood-Priest").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &FREEBOOTER), (opt, &HEXPROOF)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hidden = put(&mut game, opponent, "Negate", Zone::Hand);
    let response = put(&mut game, opponent, "Opt", Zone::Hand);
    target_hand(&mut game, player);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(opponent));
    cast(&mut game, response, None);
    settle(&mut game);
    let public = game.observe(player);
    assert!(public.players[opponent.index()].hexproof_until_end_turn);
    assert!(!public.known_hand.contains(&game.object_ref(hidden)));
    assert!(public.hand_choice.is_none());
    assert!(public.exile_links.is_empty());
    assert_eq!(game.object_view(hidden).zone, Zone::Hand);
}

#[test]
fn unavailable_exile_still_reveals_every_card_in_the_target_hand() {
    let carrier = Card::from_name("Malakir Blood-Priest").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &FREEBOOTER)]);
    for source_leaves in [false, true] {
        let player = Player::P0;
        let opponent = player.other();
        let mut game = scenario(player);
        let land = put(&mut game, opponent, "Forest", Zone::Hand);
        let second = put(
            &mut game,
            opponent,
            if source_leaves { "Negate" } else { "Bear Cub" },
            Zone::Hand,
        );
        let source = target_hand(&mut game, player);
        if source_leaves {
            game.move_object(source, Zone::Graveyard);
        }
        settle(&mut game);
        assert!(game.observe(player).hand_choice.is_none());
        for card in [land, second] {
            assert!(
                game.observe(player)
                    .known_hand
                    .contains(&game.object_ref(card))
            );
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        assert!(game.observe(player).exile_links.is_empty());
    }
}
