use crate::{replay_observed_choice, support::*, tokens};
use rustmage_core::{
    cards::{Card, Counters},
    engine::*,
};

const PALADIN: Card = Card::from_catalogue_id(8525);
const TREASURE: Card = Card::from_catalogue_id(5302);

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn make_treasure(game: &mut Game, player: Player) {
    let paladin = spawn(game, player, PALADIN, Zone::Battlefield);
    activate(game, paladin, 0);
    pay(game);
    settle(game);
    assert!(
        game.observe(player.other())
            .objects
            .iter()
            .find(|o| o.id == paladin)
            .unwrap()
            .tapped
    );
}

#[test]
fn spending_treasure_transfers_the_discard_decision_from_the_victim_to_the_caster() {
    const INTELLECT: Card = Card::from_catalogue_id(8518);
    let caster = Player::P0;
    let victim = caster.other();
    let mut root = scenario(caster);
    make_treasure(&mut root, caster);
    let source = tokens(&root.observe(caster), caster, TREASURE)[0].id;
    let spell = spawn(&mut root, caster, INTELLECT, Zone::Hand);
    let land = put(&mut root, victim, "Forest", Zone::Hand);
    let creature = put(&mut root, victim, "Hill Giant", Zone::Hand);
    for use_treasure in [false, true] {
        let mut game = root.clone();
        game.state.players[caster.index()].mana = [0, 0, u32::from(!use_treasure), 0, 0, 0];
        if use_treasure {
            act(
                &mut game,
                Action::ActivateMana {
                    card: source,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: [0; 6],
                },
            );
            act(
                &mut game,
                Action::ChooseMana {
                    production: [0, 0, 1, 0, 0, 0],
                },
            );
        }
        cast(&mut game, spell, Some(Target::Player(victim)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let discarded = if use_treasure {
            assert_eq!(game.actor(), Some(caster));
            let view = game.observe(caster);
            assert!(
                view.objects
                    .iter()
                    .any(|o| o.id == land && o.zone == Zone::Hand)
            );
            let selected = view
                .objects
                .iter()
                .find(|o| o.id == creature)
                .unwrap()
                .reference;
            let land_ref = game.object_ref(land);
            assert_eq!(
                view.actions
                    .iter()
                    .filter_map(|action| match action {
                        Action::ChooseRevealedDiscard { object } => Some(*object),
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
                [selected]
            );
            assert!(game.observe(victim).actions.is_empty());
            reject(
                &mut game,
                Action::ChooseRevealedDiscard { object: land_ref },
            );
            replay_observed_choice(
                &mut game,
                Action::ChooseRevealedDiscard { object: selected },
            );
            creature
        } else {
            assert_eq!(game.actor(), Some(victim));
            assert!(
                game.observe(caster)
                    .objects
                    .iter()
                    .all(|o| o.id != creature && o.id != land)
            );
            replay_observed_choice(&mut game, Action::Discard { card: land });
            land
        };
        settle(&mut game);
        let result = game.observe(caster);
        assert_eq!(
            result
                .objects
                .iter()
                .find(|o| o.id == discarded)
                .unwrap()
                .zone,
            Zone::Graveyard
        );
        assert_eq!(result.players[victim.index()].hand_count, 1);
    }
}

#[test]
fn a_discard_then_mill_spell_keeps_the_causes_and_victims_separate() {
    const CLUTCHES: Card = Card::from_catalogue_id(8517);
    const DUNGEON_CRAWLER: Card = Card::from_catalogue_id(8520);
    let caster = Player::P1;
    let victim = caster.other();
    let mut game = scenario(caster);
    let spell = spawn(&mut game, caster, CLUTCHES, Zone::Hand);
    let discarded =
        ["Mountain", "Grizzly Bears"].map(|name| put(&mut game, victim, name, Zone::Hand));
    let kept = spawn(&mut game, victim, DUNGEON_CRAWLER, Zone::Hand);
    let milled = ["Swamp", "Island"].map(|name| put(&mut game, victim, name, Zone::Library));
    cast(&mut game, spell, Some(Target::Player(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in discarded {
        replay_observed_choice(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    let result = game.observe(caster);
    let affected = &result.players[victim.index()];
    assert_eq!(
        (
            affected.life,
            affected.hand_count,
            affected.cards_discarded_this_turn,
            affected.cards_library_to_graveyard_this_turn
        ),
        (18, 1, 2, 2)
    );
    assert!(result.objects.iter().all(|o| o.id != kept));
    for id in discarded.into_iter().chain(milled) {
        assert_eq!(
            result.objects.iter().find(|o| o.id == id).unwrap().zone,
            Zone::Graveyard
        );
    }
}

#[test]
fn life_paid_to_two_independent_sources_creates_one_end_step_zombie_with_the_live_lord_bonus() {
    const BOOK: Card = Card::from_catalogue_id(8512);
    const DEATH_PRIEST: Card = Card::from_catalogue_id(8516);
    const ZOMBIE: Card = Card::from_catalogue_id(5258);
    for count in [1, 2] {
        let player = Player::P1;
        let mut game = scenario(player);
        spawn(&mut game, player, BOOK, Zone::Battlefield);
        spawn(&mut game, player, DEATH_PRIEST, Zone::Battlefield);
        for _ in 0..count {
            make_treasure(&mut game, player);
        }
        let before = game.observe(player.other());
        assert_eq!(before.players[player.index()].life, 20 - count);
        assert_eq!(tokens(&before, player, TREASURE).len() as i128, count);
        game.state.step = Step::Main2;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        settle(&mut game);
        let view = game.observe(player.other());
        let zombies = tokens(&view, player, ZOMBIE);
        assert_eq!(zombies.len(), usize::from(count == 2));
        if let Some(zombie) = zombies.first() {
            assert_eq!((zombie.power, zombie.toughness), (3, 3));
        }
    }
}

#[test]
fn the_sacrifice_cost_and_its_death_mode_are_independent_of_the_pump_resolving() {
    const SEPULCHER_GHOUL: Card = Card::from_catalogue_id(8539);
    const SHAMBLING_GHAST: Card = Card::from_catalogue_id(8540);
    let player = Player::P0;
    let mut game = scenario(player);
    let ghoul = spawn(&mut game, player, SEPULCHER_GHOUL, Zone::Battlefield);
    let fuel = spawn(&mut game, player, SHAMBLING_GHAST, Zone::Battlefield);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    activate(&mut game, ghoul, 0);
    let invalid = game.object_ref(ghoul);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    let chosen = game.object_ref(fuel);
    replay_observed_choice(&mut game, Action::ChooseAdditionalCost { object: chosen });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    let sacrificed = game.observe(player);
    assert_eq!(
        sacrificed
            .objects
            .iter()
            .find(|o| o.id == fuel)
            .unwrap()
            .zone,
        Zone::Graveyard
    );
    assert_eq!(
        sacrificed
            .objects
            .iter()
            .find(|o| o.id == ghoul)
            .unwrap()
            .power,
        2
    );
    replay_observed_choice(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    let resolved = game.observe(player.other());
    assert_eq!(tokens(&resolved, player, TREASURE).len(), 1);
    let grown = resolved.objects.iter().find(|o| o.id == ghoul).unwrap();
    assert_eq!((grown.power, grown.toughness), (4, 3));
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: ghoul,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}
