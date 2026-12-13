use super::{replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, CounterKind, Keywords},
    engine::*,
};

const EBONDEATH: Card = Card::from_catalogue_id(8521);
const GRIM_BOUNTY: Card = Card::from_catalogue_id(8527);
const GRIM_WANDERER: Card = Card::from_catalogue_id(8528);
const POWER_WORD_KILL: Card = Card::from_catalogue_id(8535);
const BURNING_HANDS: Card = Card::from_catalogue_id(8555);

fn observed(game: &Game, viewer: Player, id: CardId) -> ObjectView {
    game.observe(viewer)
        .objects
        .into_iter()
        .find(|object| object.id == id)
        .unwrap()
}

#[test]
fn cast_permissions_distinguish_a_same_name_death_from_an_unrelated_creature_death() {
    const HULKING_BUGBEAR: Card = Card::from_catalogue_id(8569);
    for player in [Player::P0, Player::P1] {
        for victim_card in [EBONDEATH, HULKING_BUGBEAR] {
            let mut game = scenario(player);
            let dragon = spawn(&mut game, player, EBONDEATH, Zone::Graveyard);
            let wanderer = spawn(&mut game, player, GRIM_WANDERER, Zone::Hand);
            let victim = spawn(&mut game, player.other(), victim_card, Zone::Battlefield);
            let removal = spawn(&mut game, player, GRIM_BOUNTY, Zone::Hand);
            for card in [dragon, wanderer] {
                reject(&mut game, Action::AnnounceCast { card });
            }
            cast(&mut game, removal, Some(Target::Card(victim)));
            settle(&mut game);
            let view = game.observe(player);
            assert_eq!(view.creatures_died_this_turn, 1);
            assert!(
                view.actions
                    .contains(&Action::AnnounceCast { card: wanderer })
            );
            assert_eq!(
                view.actions
                    .contains(&Action::AnnounceCast { card: dragon }),
                victim_card != EBONDEATH
            );
            if victim_card == EBONDEATH {
                reject(&mut game, Action::AnnounceCast { card: dragon });
            } else {
                let mut branch = game.clone();
                cast(&mut branch, dragon, None);
                settle(&mut branch);
                let returned = observed(&branch, player.other(), dragon);
                assert_eq!(returned.zone, Zone::Battlefield);
                assert!(returned.tapped && returned.keywords.contains(Keywords::FLYING));
            }
            cast(&mut game, wanderer, None);
            settle(&mut game);
            let resolved = observed(&game, player.other(), wanderer);
            assert_eq!(
                (resolved.zone, resolved.power, resolved.toughness),
                (Zone::Battlefield, 5, 3)
            );
        }
    }
}

#[test]
fn four_excluded_creature_types_are_filtered_before_kill_costs_can_be_paid() {
    const ASMODEUS: Card = Card::from_catalogue_id(8509);
    const BLACK_DRAGON: Card = Card::from_catalogue_id(8511);
    const MANTICORE: Card = Card::from_catalogue_id(8534);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, POWER_WORD_KILL, Zone::Hand);
    let types = [
        put(&mut game, player.other(), "Serra Angel", Zone::Battlefield),
        put(
            &mut game,
            player.other(),
            "Archfiend of the Dross",
            Zone::Battlefield,
        ),
        spawn(&mut game, player.other(), ASMODEUS, Zone::Battlefield),
        spawn(&mut game, player.other(), BLACK_DRAGON, Zone::Battlefield),
    ];
    reject(&mut game, Action::AnnounceCast { card: spell });
    let legal = spawn(&mut game, player.other(), MANTICORE, Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    for target in types {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    replay_observed_choice(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(legal),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(observed(&game, player, legal).zone, Zone::Graveyard);
}

#[test]
fn damage_and_toughness_reductions_distinguish_green_white_and_other_targets() {
    const RAY_OF_ENFEEBLEMENT: Card = Card::from_catalogue_id(8537);
    const EYES_OF_THE_BEHOLDER: Card = Card::from_catalogue_id(8522);
    let player = Player::P0;
    for (target_name, burn, ray) in [("Shivan Dragon", 2, (1, 4)), ("Gigantosaurus", 6, (6, 9))] {
        let mut root = scenario(player);
        let target = put(&mut root, player.other(), target_name, Zone::Battlefield);
        for card in [BURNING_HANDS, RAY_OF_ENFEEBLEMENT, EYES_OF_THE_BEHOLDER] {
            let mut game = root.clone();
            let spell = spawn(&mut game, player, card, Zone::Hand);
            cast(&mut game, spell, Some(Target::Card(target)));
            settle(&mut game);
            let after = observed(&game, player.other(), target);
            if card == BURNING_HANDS {
                assert_eq!(after.damage, burn);
            } else if card == RAY_OF_ENFEEBLEMENT {
                assert_eq!((after.power, after.toughness), ray);
            } else {
                assert_eq!(after.zone, Zone::Graveyard);
            }
        }
    }
    let mut game = scenario(player);
    let angel = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let spell = spawn(&mut game, player, RAY_OF_ENFEEBLEMENT, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(angel)));
    settle(&mut game);
    assert_eq!(observed(&game, player, angel).zone, Zone::Graveyard);
}

#[test]
fn a_granted_death_trigger_returns_the_physical_creature_under_its_owner() {
    const FEIGN_DEATH: Card = Card::from_catalogue_id(8524);
    const PRICE_OF_LOYALTY: Card = Card::from_catalogue_id(8579);
    const RED_DRAGON: Card = Card::from_catalogue_id(8580);
    let owner = Player::P1;
    let borrower = owner.other();
    let mut game = scenario(borrower);
    let creature = spawn(&mut game, owner, RED_DRAGON, Zone::Battlefield);
    let original = observed(&game, owner, creature).reference;
    let borrow = spawn(&mut game, borrower, PRICE_OF_LOYALTY, Zone::Hand);
    let protect = spawn(&mut game, borrower, FEIGN_DEATH, Zone::Hand);
    let remove = spawn(&mut game, borrower, GRIM_BOUNTY, Zone::Hand);
    cast(&mut game, borrow, Some(Target::Card(creature)));
    settle(&mut game);
    let stolen = observed(&game, owner, creature);
    assert_eq!(stolen.controller, borrower);
    assert!(stolen.keywords.contains(Keywords::HASTE));
    cast(&mut game, protect, Some(Target::Card(creature)));
    settle(&mut game);
    cast(&mut game, remove, Some(Target::Card(creature)));
    settle(&mut game);
    let returned = observed(&game, owner.other(), creature);
    assert_eq!(
        (returned.zone, returned.controller, returned.tapped),
        (Zone::Battlefield, owner, true)
    );
    assert_ne!(returned.reference, original);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(game.observe(owner).players[borrower.index()].life, 16);
}
