use crate::{replay_observed_choice, support::*};
use rustmage_core::{cards::Card, engine::*, rng::Rng};

const GOBLIN: Card = Card::from_catalogue_id(5324);
const TREASURE: Card = Card::from_catalogue_id(5302);

fn tokens(view: &Observation, player: Player, identity: Card) -> Vec<&ObjectView> {
    view.objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == player
                && o.card == identity
                && o.token.is_some()
        })
        .collect()
}

#[test]
fn observers_and_token_batches_use_the_kept_die_in_both_players_views() {
    const BARBARIAN_CLASS: Card = Card::from_catalogue_id(8551);
    const BRAZEN_DWARF: Card = Card::from_catalogue_id(8554);
    const CRITICAL_HIT: Card = Card::from_catalogue_id(8557);
    const SWARMING_GOBLINS: Card = Card::from_catalogue_id(8582);
    for player in [Player::P0, Player::P1] {
        for (seed, kept, ignored, goblins) in [(7, 8, 5, 1), (0, 16, 1, 2), (1, 20, 6, 3)] {
            let mut game = scenario(player);
            spawn(&mut game, player, BARBARIAN_CLASS, Zone::Battlefield);
            spawn(&mut game, player, BRAZEN_DWARF, Zone::Battlefield);
            let hit = spawn(&mut game, player, CRITICAL_HIT, Zone::Graveyard);
            let spell = spawn(&mut game, player, SWARMING_GOBLINS, Zone::Hand);
            cast(&mut game, spell, None);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert!(game.observe(player).last_dice_roll.is_none());
            game.state.rng = Rng(seed);
            act(&mut game, Action::Pass);
            replay_observed_choice(&mut game, Action::Pass);
            for viewer in [player, player.other()] {
                let view = game.observe(viewer);
                let roll = view.last_dice_roll.as_ref().unwrap();
                assert_eq!(
                    (roll.player, roll.sides, roll.sequence, roll.modifier),
                    (player, 20, 1, 0)
                );
                assert_eq!(roll.kept, [kept]);
                assert_eq!(roll.ignored, [ignored]);
                assert_eq!(tokens(&view, player, GOBLIN).len(), goblins);
            }
            while game.observe(player).decision == "order_triggers" {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
            }
            settle(&mut game);
            let own = game.observe(player);
            assert_eq!(own.players[player.other().index()].life, 19);
            let zone = own.objects.iter().find(|o| o.id == hit).unwrap().zone;
            assert_eq!(
                zone,
                if kept == 20 {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
            assert!(
                tokens(&own, player, GOBLIN)
                    .iter()
                    .all(|token| (token.power, token.toughness) == (1, 1))
            );
        }
    }
}

#[test]
fn choosing_a_modal_spell_forks_the_team_bonus_from_the_token_creation() {
    const PAIR_OF_GOBLINS: Card = Card::from_catalogue_id(8590);
    let player = Player::P1;
    let mut root = scenario(player);
    let ours = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(
        &mut root,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = spawn(&mut root, player, PAIR_OF_GOBLINS, Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    let options: Vec<_> = root
        .observe(player)
        .actions
        .into_iter()
        .filter_map(|a| match a {
            Action::ChooseMode { mode } => Some(mode),
            _ => None,
        })
        .collect();
    assert_eq!(options, [0, 1]);
    for mode in options {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseMode { mode });
        pay(&mut game);
        settle(&mut game);
        let view = game.observe(player.other());
        assert_eq!(
            view.objects.iter().find(|o| o.id == ours).unwrap().power,
            if mode == 0 { 4 } else { 2 }
        );
        assert_eq!(
            view.objects.iter().find(|o| o.id == theirs).unwrap().power,
            2
        );
        assert_eq!(
            tokens(&view, player, GOBLIN).len(),
            if mode == 0 { 0 } else { 2 }
        );
    }
}

#[test]
fn a_treasure_replacement_applies_to_its_controller_and_requires_the_spell_to_resolve() {
    const XORN: Card = Card::from_catalogue_id(8587);
    const WEAPONRY: Card = Card::from_catalogue_id(8570);
    const POWER_WORD_KILL: Card = Card::from_catalogue_id(8535);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        for xorn_controller in [player, opponent] {
            let mut root = scenario(player);
            spawn(&mut root, xorn_controller, XORN, Zone::Battlefield);
            let victim = put(&mut root, opponent, "Hill Giant", Zone::Battlefield);
            let spell = spawn(&mut root, player, WEAPONRY, Zone::Hand);
            let answer = spawn(&mut root, opponent, POWER_WORD_KILL, Zone::Hand);
            cast(&mut root, spell, Some(Target::Card(victim)));
            let mut interrupted = root.clone();
            if interrupted.actor() != Some(opponent) {
                act(&mut interrupted, Action::Pass);
            }
            cast(&mut interrupted, answer, Some(Target::Card(victim)));
            settle(&mut interrupted);
            let failed = interrupted.observe(player);
            assert_eq!(
                failed.objects.iter().find(|o| o.id == victim).unwrap().zone,
                Zone::Graveyard
            );
            assert!(tokens(&failed, player, TREASURE).is_empty());
            settle(&mut root);
            let resolved = root.observe(opponent);
            assert_eq!(
                resolved
                    .objects
                    .iter()
                    .find(|o| o.id == victim)
                    .unwrap()
                    .damage,
                2
            );
            assert_eq!(
                tokens(&resolved, player, TREASURE).len(),
                if xorn_controller == player { 2 } else { 1 }
            );
            assert!(tokens(&resolved, opponent, TREASURE).is_empty());
        }
    }
}
