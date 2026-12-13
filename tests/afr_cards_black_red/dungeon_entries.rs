use super::{replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, CounterKind, Keywords},
    engine::*,
};

const MAD_MAGE: Card = Card::from_catalogue_id(8693);
const LOST_MINE: Card = Card::from_catalogue_id(8694);
const TOMB: Card = Card::from_catalogue_id(8695);

pub(super) fn reach_dungeon_choice(game: &mut Game, player: Player) {
    for _ in 0..12 {
        if game.observe(player).dungeon_choice.is_some() {
            return;
        }
        let actor = game.actor().unwrap();
        let view = game.observe(actor);
        assert!(!view.stack.is_empty() || view.resolving.is_some());
        act(game, Action::Pass);
    }
    panic!("expected a dungeon decision");
}

fn enter_tomb(game: &mut Game, player: Player) -> ObjectRef {
    reach_dungeon_choice(game, player);
    let owner = game.observe(player);
    let mut offered: Vec<_> = owner
        .actions
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseDungeon { dungeon } => Some(dungeon),
            _ => None,
        })
        .collect();
    offered.sort_unstable();
    assert_eq!(offered, [MAD_MAGE, LOST_MINE, TOMB]);
    assert!(game.observe(player.other()).dungeon_choice.is_none());
    replay_observed_choice(game, Action::ChooseDungeon { dungeon: TOMB });
    let position = game.observe(player).dungeons.unwrap()[player.index()]
        .current
        .unwrap();
    assert_eq!((position.dungeon, position.room), (TOMB, 0));
    assert_eq!(
        game.observe(player.other()).dungeons.unwrap()[player.index()].current,
        Some(position)
    );
    settle(game);
    position.object
}

#[test]
fn optional_graveyard_return_and_a_subsequent_death_advance_the_same_dungeon_object() {
    const REVERSAL: Card = Card::from_catalogue_id(8523);
    const SKELETONS: Card = Card::from_catalogue_id(8514);
    const GRIM_BOUNTY: Card = Card::from_catalogue_id(8527);
    let player = Player::P1;
    let mut root = scenario(player);
    let creature = spawn(&mut root, player, SKELETONS, Zone::Graveyard);
    let spell = spawn(&mut root, player, REVERSAL, Zone::Hand);
    for select in [false, true] {
        let mut game = root.clone();
        cast(&mut game, spell, select.then_some(Target::Card(creature)));
        let marker = enter_tomb(&mut game, player);
        let first = game.observe(player);
        assert_eq!(first.players[0].life, 19);
        assert_eq!(first.players[1].life, 19);
        assert_eq!(
            first
                .objects
                .iter()
                .find(|o| o.id == creature)
                .unwrap()
                .zone,
            if select { Zone::Hand } else { Zone::Graveyard }
        );
        if select {
            cast(&mut game, creature, None);
            settle(&mut game);
            let destroy = spawn(&mut game, player, GRIM_BOUNTY, Zone::Hand);
            cast(&mut game, destroy, Some(Target::Card(creature)));
            reach_dungeon_choice(&mut game, player);
            let advanced = game.observe(player);
            assert_eq!(
                advanced.dungeons.unwrap()[player.index()]
                    .current
                    .unwrap()
                    .object,
                marker
            );
            assert_eq!(
                advanced
                    .objects
                    .iter()
                    .find(|o| o.id == creature)
                    .unwrap()
                    .zone,
                Zone::Graveyard
            );
            assert_eq!(
                advanced
                    .actions
                    .iter()
                    .filter(|a| matches!(a, Action::ChooseDungeonRoom { .. }))
                    .count(),
                2
            );
            assert!(
                !advanced
                    .actions
                    .iter()
                    .any(|a| matches!(a, Action::ChooseDungeon { .. }))
            );
        }
    }
}

#[test]
fn entering_or_targeting_with_venture_preserves_the_source_specific_result() {
    const ACERERAK: Card = Card::from_catalogue_id(8508);
    const DROP: Card = Card::from_catalogue_id(8536);
    const KICK: Card = Card::from_catalogue_id(8573);
    for identity in [ACERERAK, DROP, KICK] {
        let player = Player::P0;
        let mut game = scenario(player);
        let target = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let spell = spawn(&mut game, player, identity, Zone::Hand);
        let original = game.object_ref(spell);
        cast(
            &mut game,
            spell,
            (identity != ACERERAK).then_some(Target::Card(target)),
        );
        enter_tomb(&mut game, player);
        let view = game.observe(player);
        let source = view.objects.iter().find(|o| o.id == spell).unwrap();
        let affected = view.objects.iter().find(|o| o.id == target).unwrap();
        if identity == ACERERAK {
            assert_eq!(source.zone, Zone::Hand);
            assert_ne!(source.reference, original);
        } else if identity == DROP {
            assert_eq!(source.attached_to, Some(affected.reference));
            assert_eq!((affected.power, affected.toughness), (1, 1));
        } else {
            assert_eq!(source.zone, Zone::Graveyard);
            assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
            assert!(affected.keywords.contains(Keywords::HASTE));
        }
    }
}

#[test]
fn lethal_spell_damage_ventures_for_the_departed_giants_controller() {
    const ZALTO: Card = Card::from_catalogue_id(8591);
    const FIREBALL: Card = Card::from_catalogue_id(8562);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let giant = spawn(&mut game, opponent, ZALTO, Zone::Battlefield);
    let spell = spawn(&mut game, player, FIREBALL, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(giant)));
    enter_tomb(&mut game, opponent);
    let view = game.observe(player);
    assert_eq!(view.last_dice_roll.unwrap().player, player);
    assert_eq!(
        view.objects.iter().find(|o| o.id == giant).unwrap().zone,
        Zone::Graveyard
    );
    let dungeons = view.dungeons.unwrap();
    assert!(dungeons[player.index()].current.is_none());
    assert_eq!(dungeons[opponent.index()].current.unwrap().dungeon, TOMB);
}
