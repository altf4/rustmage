//! Target, activation, and token wiring for original Core Set 2020 cards.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_if_pending(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn token_ids(game: &Game, recipe: u16) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(id, object)| {
            (object.card == Card::from_catalogue_id(recipe) && object.zone == Zone::Battlefield)
                .then_some(id as CardId)
        })
        .collect()
}

#[test]
fn aerial_assault_requires_a_tapped_creature_and_gains_life_after_failed_destruction() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let assault = put(&mut game, player, "Aerial Assault", Zone::Hand);
    put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    put(
        &mut game,
        opponent,
        "Sephara, Sky's Blade",
        Zone::Battlefield,
    );
    let target_id = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    let grounded = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(target_id).contains(Keywords::INDESTRUCTIBLE));
    game.state.objects[target_id as usize].tapped = true;
    act(&mut game, Action::AnnounceCast { card: assault });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(grounded),
        },
    );
    target(&mut game, Target::Card(target_id));
    pay(&mut game);

    let mut untapped = game.clone();
    untapped.state.objects[target_id as usize].tapped = false;
    settle(&mut untapped);
    assert_eq!(untapped.state.players[player.index()].life, 20);

    settle(&mut game);
    assert!(game.on_battlefield(target_id));
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn cavalier_of_dawn_creates_for_the_targets_controller_and_returns_an_own_artifact() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let dawn = put(&mut game, player, "Cavalier of Dawn", Zone::Hand);
    let enemy = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    put(
        &mut game,
        opponent,
        "Sephara, Sky's Blade",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let relic = put(&mut game, player, "Short Bow", Zone::Graveyard);
    let foreign = put(&mut game, opponent, "Short Bow", Zone::Graveyard);
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, dawn, None);
    pass_pair(&mut game);
    assert!(game.keywords(dawn).contains(Keywords::VIGILANCE));

    let mut no_target = game.clone();
    finish_targets(&mut no_target);
    settle(&mut no_target);
    assert!(token_ids(&no_target, 5273).is_empty());

    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target(&mut game, Target::Card(enemy));
    finish_targets(&mut game);
    settle(&mut game);
    assert!(game.on_battlefield(enemy));
    let golems = token_ids(&game, 5273);
    assert_eq!(golems.len(), 1);
    assert_eq!(game.object_view(golems[0]).controller, opponent);
    assert_eq!(stats(&game, golems[0]), (3, 3));

    cast(&mut game, murder, Some(Target::Card(dawn)));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    target(&mut game, Target::Card(relic));
    settle(&mut game);
    assert_eq!(game.object_view(relic).zone, Zone::Hand);
}

#[test]
fn cerulean_drake_sacrifices_to_counter_only_a_spell_targeting_its_controller() {
    let caster = Player::P0;
    let player = caster.other();
    let mut game = scenario(caster);
    let drake = put(&mut game, player, "Cerulean Drake", Zone::Battlefield);
    let shock = put(&mut game, caster, "Shock", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(
        game.keywords(drake)
            .contains(Keywords::FLYING.union(Keywords::PROTECTION_RED))
    );
    let activation = Action::AnnounceActivate {
        card: drake,
        ability: 0,
        counter_payment: Counters::default(),
    };

    let mut only_creature = game.clone();
    cast(&mut only_creature, shock, Some(Target::Card(creature)));
    act(&mut only_creature, Action::Pass);
    reject(&mut only_creature, activation.clone());

    cast(&mut game, shock, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    act(&mut game, activation);
    target(&mut game, Target::Spell(shock));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(drake).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn portal_of_sanctuary_has_own_turn_timing_and_returns_current_auras_without_equipment() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let portal = put(&mut game, player, "Portal of Sanctuary", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, opponent, "Pacifism", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let bearer = game.object_ref(creature);
    game.state.objects[aura as usize].attached_to = Some(bearer);
    assert!(game.attach_equipment(game.object_ref(equipment), bearer));
    let mut opposing_turn = game.clone();
    opposing_turn.state.active = opponent;
    reject(
        &mut opposing_turn,
        Action::AnnounceActivate {
            card: portal,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );

    game.state.step = Step::Upkeep;
    announce_activation(&mut game, portal, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    target(&mut game, Target::Card(creature));
    pay(&mut game);
    assert!(game.object_view(portal).tapped);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_view(aura).zone, Zone::Hand);
    assert_eq!(game.object_view(aura).owner, opponent);
    assert!(game.on_battlefield(equipment));
    assert!(game.object_view(equipment).attached_to.is_none());
}

#[test]
fn mu_yanling_sky_dancer_weakens_a_flyer_and_creates_a_blue_elemental_bird() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let mu = put(&mut game, player, "Mu Yanling, Sky Dancer", Zone::Hand);
    let flyer = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    cast(&mut game, mu, None);
    settle(&mut game);
    assert_eq!(game.object_view(mu).counters.loyalty, 2);
    announce_activation(&mut game, mu, 0);

    let mut omitted = game.clone();
    finish_targets(&mut omitted);
    pay_if_pending(&mut omitted);
    settle(&mut omitted);
    assert_eq!(omitted.object_view(mu).counters.loyalty, 4);
    assert_eq!(stats(&omitted, flyer), (4, 4));

    target(&mut game, Target::Card(flyer));
    finish_targets(&mut game);
    pay_if_pending(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(mu).counters.loyalty, 4);
    assert_eq!(stats(&game, flyer), (2, 4));
    assert!(!game.keywords(flyer).contains(Keywords::FLYING));

    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, opponent);
    assert_eq!(stats(&game, flyer), (2, 4));
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player);
    assert_eq!(stats(&game, flyer), (4, 4));
    assert!(game.keywords(flyer).contains(Keywords::FLYING));

    game.state.step = Step::Main1;
    announce_activation(&mut game, mu, 1);
    pay_if_pending(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(mu).counters.loyalty, 1);
    let birds = token_ids(&game, 10914);
    assert_eq!(birds.len(), 1);
    let bird = game.object_view(birds[0]);
    assert_eq!((bird.power, bird.toughness), (4, 4));
    assert_eq!(bird.colors, 2);
    assert!(bird.has_subtype("Bird") && bird.has_subtype("Elemental"));
    assert!(bird.keywords.contains(Keywords::FLYING));
}

#[test]
fn planar_cleansing_leaves_lands_and_indestructible_permanents() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Planar Cleansing", Zone::Hand);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let enchantment = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let sephara = put(
        &mut game,
        opponent,
        "Sephara, Sky's Blade",
        Zone::Battlefield,
    );
    let flyer = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert!(game.on_battlefield(land) && game.on_battlefield(flyer));
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(game.object_view(sephara).zone, Zone::Graveyard);
}

#[test]
fn leyline_of_sanctity_begins_on_the_battlefield_and_blocks_opposing_player_targets() {
    let player = Player::P0;
    let opponent = player.other();
    let leyline = Card::from_name("Leyline of Sanctity").unwrap();
    let mut opening = Game::new(Config {
        decks: [vec![leyline; 7], vec![Card::Forest; 7]],
        seed: 20261023,
        starting_player: player,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    act(&mut opening, Action::Keep);
    act(&mut opening, Action::Keep);
    let choice = opening
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::BeginOnBattlefield { .. }))
        .unwrap();
    let Action::BeginOnBattlefield { object } = choice else {
        unreachable!()
    };
    act(&mut opening, choice);
    act(&mut opening, Action::FinishOpeningHand);
    assert_eq!(opening.object_view(object.card).zone, Zone::Battlefield);

    let mut game = scenario(opponent);
    let shield = put(&mut game, player, "Leyline of Sanctity", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    let mut removed = game.clone();
    removed.move_object(shield, Zone::Graveyard);
    target(&mut removed, Target::Player(player));
    pay(&mut removed);
    settle(&mut removed);
    assert_eq!(removed.state.players[player.index()].life, 18);

    target(&mut game, Target::Player(opponent));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[opponent.index()].life, 18);
}
