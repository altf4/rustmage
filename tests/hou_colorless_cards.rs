use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const OPPONENT: Player = Player::P1;
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn select_cost(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn activate(
    game: &mut Game,
    source: CardId,
    ability: u16,
    target: Option<Target>,
    payment: Option<CardId>,
) {
    act(game, announce_ability(source, ability));
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if let Some(card) = payment {
        let choice = select_cost(game, card);
        act(game, choice);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn mana_action(card: CardId, ability: u16, production: Mana) -> Action {
    Action::AnnounceMana {
        card,
        ability,
        production,
        counter_payment: Counters::default(),
    }
}

fn produce(game: &mut Game, card: CardId, ability: u16, production: Mana) {
    act(game, mana_action(card, ability, production));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn resolve_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn crypt_gains_life_and_uses_an_independent_mana_for_its_three_colored_outputs() {
    let mut game = scenario(PLAYER);
    let crypt = put(&mut game, PLAYER, "Crypt of the Eternals", Zone::Hand);
    let forest = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: crypt });
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].life, 21);
    game.state.players[PLAYER.index()].mana = [0; 6];
    for color in [1, 2, 3] {
        let mut branch = game.clone();
        let mut output = [0; 6];
        output[color] = 1;
        let ability = mana_action(crypt, 1, output);
        act(&mut branch, ability);
        act(&mut branch, Action::TapMana { card: forest });
        pay(&mut branch);
        assert!(branch.object_view(crypt).tapped);
        assert_eq!(branch.state.players[PLAYER.index()].mana, output);
    }
    produce(&mut game, crypt, 0, COLORLESS);
    assert_eq!(game.state.players[PLAYER.index()].mana, COLORLESS);
}

#[test]
fn crook_exiles_one_exact_target_and_exiles_itself_to_clear_both_graveyards() {
    let mut game = scenario(PLAYER);
    let crook = put(&mut game, PLAYER, "Crook of Condemnation", Zone::Hand);
    let ours = put(&mut game, PLAYER, "Forest", Zone::Graveyard);
    let theirs = put(&mut game, OPPONENT, "Grizzly Bears", Zone::Graveyard);
    let another = put(&mut game, OPPONENT, "Opt", Zone::Graveyard);
    cast(&mut game, crook, None);
    settle(&mut game);
    activate(&mut game, crook, 0, Some(Target::Card(theirs)), None);
    settle(&mut game);
    assert_eq!(game.object_view(theirs).zone, Zone::Exile);
    assert_eq!(game.object_view(another).zone, Zone::Graveyard);
    assert!(game.object_view(crook).tapped);
    activate(&mut game, crook, 1, None, None);
    assert_eq!(game.object_view(crook).zone, Zone::Exile);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Exile);
    assert_eq!(game.object_view(another).zone, Zone::Exile);
}

#[test]
fn the_desert_sacrifice_pays_for_scavenger_grounds_and_dunes_triggers_before_it() {
    let mut game = scenario(PLAYER);
    let grounds = put(&mut game, PLAYER, "Scavenger Grounds", Zone::Battlefield);
    let dunes = put(&mut game, PLAYER, "Dunes of the Dead", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Plains", Zone::Battlefield);
    let first = put(&mut game, PLAYER, "Opt", Zone::Graveyard);
    let second = put(&mut game, OPPONENT, "Forest", Zone::Graveyard);
    let mut mana_branch = game.clone();
    for card in [grounds, dunes] {
        produce(&mut mana_branch, card, 0, COLORLESS);
    }
    assert_eq!(mana_branch.state.players[PLAYER.index()].mana[5], 10);
    act(&mut game, announce_ability(grounds, 1));
    let invalid = select_cost(&game, land);
    reject(&mut game, invalid);
    let payment = select_cost(&game, dunes);
    act(&mut game, payment);
    pay(&mut game);
    assert_eq!(game.object_view(dunes).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 2);
    resolve_pair(&mut game);
    let zombie = game.controlled_token_ids(PLAYER).next().unwrap();
    let token = game.object_view(zombie);
    assert!(token.has_subtype("Zombie"));
    assert_eq!((token.colors, token.power, token.toughness), (4, 2, 2));
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    settle(&mut game);
    for id in [dunes, first, second] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn endless_sands_returns_its_linked_creature_cards_under_their_owners_without_returning_animated_lands()
 {
    let mut game = scenario(PLAYER);
    let sands = put(&mut game, PLAYER, "Endless Sands", Zone::Battlefield);
    let other_sands = put(&mut game, PLAYER, "Endless Sands", Zone::Battlefield);
    let owned_creature = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let borrowed_creature = put(&mut game, OPPONENT, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed_creature), PLAYER);
    let animated_land = put(&mut game, PLAYER, "Hostile Desert", Zone::Battlefield);
    let grave_land = put(&mut game, PLAYER, "Forest", Zone::Graveyard);
    activate(&mut game, animated_land, 1, None, Some(grave_land));
    settle(&mut game);
    assert!(game.object_view(animated_land).is_creature());
    activate(
        &mut game,
        other_sands,
        1,
        Some(Target::Card(owned_creature)),
        None,
    );
    settle(&mut game);
    activate(
        &mut game,
        sands,
        1,
        Some(Target::Card(borrowed_creature)),
        None,
    );
    settle(&mut game);
    game.state.objects[sands as usize].tapped = false;
    activate(&mut game, sands, 1, Some(Target::Card(animated_land)), None);
    settle(&mut game);
    game.state.objects[sands as usize].tapped = false;
    activate(&mut game, sands, 2, None, None);
    assert_eq!(game.object_view(sands).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(borrowed_creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed_creature).controller, OPPONENT);
    assert_eq!(game.object_view(owned_creature).zone, Zone::Exile);
    assert_eq!(game.object_view(animated_land).zone, Zone::Exile);
}

#[test]
fn hostile_desert_exiles_an_own_land_and_retains_its_land_type_and_abilities() {
    let mut game = scenario(PLAYER);
    let desert = put(&mut game, PLAYER, "Hostile Desert", Zone::Hand);
    let own_land = put(&mut game, PLAYER, "Island", Zone::Graveyard);
    let foreign_land = put(&mut game, OPPONENT, "Forest", Zone::Graveyard);
    let own_spell = put(&mut game, PLAYER, "Opt", Zone::Graveyard);
    act(&mut game, Action::PlayLand { card: desert });
    let mut mana_branch = game.clone();
    produce(&mut mana_branch, desert, 0, COLORLESS);
    act(&mut game, announce_ability(desert, 1));
    for card in [foreign_land, own_spell] {
        let illegal = select_cost(&game, card);
        reject(&mut game, illegal);
    }
    let payment = select_cost(&game, own_land);
    act(&mut game, payment);
    pay(&mut game);
    assert_eq!(game.object_view(own_land).zone, Zone::Exile);
    settle(&mut game);
    let view = game.object_view(desert);
    assert_eq!(view.kinds & 3, 3);
    assert_eq!((view.power, view.toughness), (3, 4));
    assert!(view.has_subtype("Desert"));
    assert!(view.has_subtype("Elemental"));
    reject(&mut game, mana_action(desert, 0, COLORLESS));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.object_view(desert).is_creature());
}

#[test]
fn the_five_colored_deserts_offer_independent_colorless_life_and_sacrifice_costs() {
    for (name, color, generic, colored) in [
        ("Shefet Dunes", 0, 2, 2),
        ("Ipnu Rivulet", 1, 1, 1),
        ("Ifnir Deadlands", 2, 2, 2),
        ("Ramunap Ruins", 3, 2, 2),
        ("Hashep Oasis", 4, 1, 2),
    ] {
        let mut game = scenario(PLAYER);
        let desert = put(&mut game, PLAYER, name, Zone::Battlefield);
        let mut colorless = game.clone();
        produce(&mut colorless, desert, 0, COLORLESS);
        assert_eq!(colorless.state.players[PLAYER.index()].mana[5], 9);
        assert_eq!(colorless.state.players[PLAYER.index()].life, 20);

        let mut paid_life = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        produce(&mut paid_life, desert, 1, production);
        assert_eq!(paid_life.state.players[PLAYER.index()].mana[color], 9);
        assert_eq!(paid_life.state.players[PLAYER.index()].life, 19);

        let friendly = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, OPPONENT, "Giant Spider", Zone::Battlefield);
        let opponent_cards: Vec<_> = (0..5)
            .map(|_| put(&mut game, OPPONENT, "Forest", Zone::Library))
            .collect();
        let target = match name {
            "Hashep Oasis" => Some(Target::Card(friendly)),
            "Ifnir Deadlands" => Some(Target::Card(enemy)),
            "Ipnu Rivulet" => Some(Target::Player(OPPONENT)),
            _ => None,
        };
        let mut at_instant = game.clone();
        act(&mut at_instant, Action::Pass);
        act(&mut at_instant, Action::Pass);
        assert_eq!(at_instant.state.step, Step::BeginCombat);
        at_instant.state.players[PLAYER.index()].mana = [8; 6];
        if matches!(name, "Hashep Oasis" | "Ifnir Deadlands" | "Shefet Dunes") {
            reject(&mut at_instant, announce_ability(desert, 2));
        } else {
            act(&mut at_instant, announce_ability(desert, 2));
        }
        let mut exact_mana = [0; 6];
        exact_mana[color] = colored;
        exact_mana[5] = generic;
        game.state.players[PLAYER.index()].mana = exact_mana;
        activate(&mut game, desert, 2, target, Some(desert));
        assert_eq!(game.object_view(desert).zone, Zone::Graveyard);
        assert_eq!(game.state.players[PLAYER.index()].mana, [0; 6]);
        settle(&mut game);
        match name {
            "Hashep Oasis" => assert_eq!(stats(&game, friendly), (5, 5)),
            "Ifnir Deadlands" => assert_eq!(game.counter_count(enemy, CounterKind::MinusOne), 2),
            "Ipnu Rivulet" => {
                assert_eq!(
                    opponent_cards
                        .iter()
                        .filter(|&&id| game.object_view(id).zone == Zone::Graveyard)
                        .count(),
                    4
                );
            }
            "Ramunap Ruins" => assert_eq!(game.state.players[OPPONENT.index()].life, 18),
            "Shefet Dunes" => {
                assert_eq!(stats(&game, friendly), (3, 3));
                let entrant = put(&mut game, PLAYER, "Bear Cub", Zone::Battlefield);
                assert_eq!(stats(&game, entrant), (2, 2));
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn wall_uses_either_exact_desert_zone_and_excludes_creatures_and_battles_as_targets() {
    for zone in [Zone::Battlefield, Zone::Graveyard] {
        let mut game = scenario(PLAYER);
        let wall = put(
            &mut game,
            PLAYER,
            "Wall of Forgotten Pharaohs",
            Zone::Battlefield,
        );
        let their_desert = put(&mut game, OPPONENT, "Scavenger Grounds", zone);
        let other = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let walker = put(
            &mut game,
            OPPONENT,
            "Jace, Arcane Strategist",
            Zone::Battlefield,
        );
        game.state.objects[walker as usize].counters.loyalty = 4;
        let battle = put(
            &mut game,
            OPPONENT,
            "Invasion of Belenon",
            Zone::Battlefield,
        );
        game.add_counter(battle, CounterKind::Defense, 5);
        game.set_battle_protector(game.object_ref(battle), PLAYER);
        reject(&mut game, announce_ability(wall, 0));
        assert_eq!(game.object_view(their_desert).zone, zone);
        let desert = put(&mut game, PLAYER, "Scavenger Grounds", zone);
        act(&mut game, announce_ability(wall, 0));
        for illegal in [other, battle] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(illegal),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(walker),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        game.move_object(desert, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(walker).counters.loyalty, 3);
        assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    }
}

#[test]
fn sunset_pyramid_enters_with_brick_counters_and_scry_needs_none() {
    let mut game = scenario(PLAYER);
    let pyramid = put(&mut game, PLAYER, "Sunset Pyramid", Zone::Hand);
    for _ in 0..4 {
        put(&mut game, PLAYER, "Forest", Zone::Library);
    }
    cast(&mut game, pyramid, None);
    settle(&mut game);
    assert_eq!(game.counter_count(pyramid, CounterKind::Brick), 3);
    let mut counter_payment = Counters::default();
    counter_payment.add(CounterKind::Brick, 1);
    let draw = Action::AnnounceActivate {
        card: pyramid,
        ability: 0,
        counter_payment,
    };
    for remaining in [2, 1, 0] {
        act(&mut game, draw.clone());
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(pyramid, CounterKind::Brick), remaining);
        assert!(game.object_view(pyramid).tapped);
        game.state.objects[pyramid as usize].tapped = false;
    }
    assert_eq!(game.state.players[PLAYER.index()].cards_drawn_this_turn, 3);
    reject(&mut game, draw);
    activate(&mut game, pyramid, 1, None, None);
    resolve_pair(&mut game);
    assert_eq!(
        game.observe(PLAYER).library_choice.unwrap().remaining.len(),
        1
    );
    assert!(game.observe(OPPONENT).library_choice.is_none());
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Bottom,
                ..
            }
        )
    });
    settle(&mut game);
    assert_eq!(game.counter_count(pyramid, CounterKind::Brick), 0);
}

#[test]
fn mirage_mirror_rechecks_exact_targets_and_copies_a_live_artifact_or_creature_until_cleanup() {
    let mut game = scenario(PLAYER);
    let mirror = put(&mut game, PLAYER, "Mirage Mirror", Zone::Battlefield);
    let artifact = put(&mut game, PLAYER, "Mind Stone", Zone::Battlefield);
    let flyer = put(&mut game, OPPONENT, "Serra Angel", Zone::Battlefield);
    activate(&mut game, mirror, 0, Some(Target::Card(flyer)), None);
    activate(&mut game, mirror, 0, Some(Target::Card(artifact)), None);
    resolve_pair(&mut game);
    assert_eq!(game.object_view(mirror).name, "Mind Stone");
    let mut stale = game.clone();
    stale.move_object(flyer, Zone::Exile);
    stale.move_object(flyer, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(mirror).name, "Mind Stone");
    settle(&mut game);
    assert_eq!(game.object_view(mirror).name, "Serra Angel");
    assert!(game.keywords(mirror).contains(Keywords::FLYING));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.object_view(mirror).name, "Mirage Mirror");
}

#[test]
fn sarcophagus_allows_a_paid_cycling_discard_then_exiles_the_cast_spell_and_an_ordinary_discard() {
    let mut game = scenario(PLAYER);
    let sarcophagus = put(&mut game, PLAYER, "Abandoned Sarcophagus", Zone::Hand);
    let cycle = put(&mut game, PLAYER, "Djeru's Renunciation", Zone::Hand);
    let discarded = put(&mut game, PLAYER, "Hollow One", Zone::Hand);
    let opponent = put(&mut game, OPPONENT, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, PLAYER, "Thrill of Possibility", Zone::Hand);
    let land = put(&mut game, PLAYER, "Desert of the Mindful", Zone::Graveyard);
    for _ in 0..4 {
        put(&mut game, PLAYER, "Forest", Zone::Library);
    }
    cast(&mut game, sarcophagus, None);
    settle(&mut game);
    activate(&mut game, cycle, 0, None, None);
    assert_eq!(game.object_view(cycle).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(
        !game
            .legal_actions()
            .contains(&Action::PlayLand { card: land })
    );
    cast(&mut game, cycle, Some(Target::Card(opponent)));
    settle(&mut game);
    assert!(game.object_view(opponent).tapped);
    assert_eq!(game.object_view(cycle).zone, Zone::Exile);
    act(&mut game, Action::AnnounceCast { card: spell });
    let payment = select_cost(&game, discarded);
    act(&mut game, payment);
    pay(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Exile);
    settle(&mut game);
}

#[test]
fn hollow_one_has_paid_cycling_and_counts_each_committed_discard_once() {
    let mut game = scenario(PLAYER);
    let cycling = put(&mut game, PLAYER, "Hollow One", Zone::Hand);
    let castable = put(&mut game, PLAYER, "Hollow One", Zone::Hand);
    let discard = put(&mut game, PLAYER, "Mountain", Zone::Hand);
    let spell = put(&mut game, PLAYER, "Thrill of Possibility", Zone::Hand);
    for _ in 0..5 {
        put(&mut game, PLAYER, "Forest", Zone::Library);
    }
    let quoted = |game: &Game| {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: castable });
        branch.observe(PLAYER).payment_request.unwrap().generic
    };
    assert_eq!(quoted(&game), 5);
    activate(&mut game, cycling, 0, None, None);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].cards_drawn_this_turn, 1);
    assert_eq!(quoted(&game), 3);
    act(&mut game, Action::AnnounceCast { card: spell });
    let payment = select_cost(&game, discard);
    act(&mut game, payment);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(quoted(&game), 1);
    cast(&mut game, castable, None);
    settle(&mut game);
    assert_eq!(stats(&game, castable), (4, 4));
}

#[test]
fn gift_pays_an_optional_own_creature_card_at_combat_and_creates_a_temporarily_hasty_copy() {
    let mut game = scenario(PLAYER);
    let gift = put(&mut game, PLAYER, "God-Pharaoh's Gift", Zone::Hand);
    let ours = put(&mut game, PLAYER, "Serra Angel", Zone::Graveyard);
    let theirs = put(&mut game, OPPONENT, "Grizzly Bears", Zone::Graveyard);
    cast(&mut game, gift, None);
    settle(&mut game);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    game.prepare_triggers();
    resolve_pair(&mut game);
    let illegal = Action::SelectResolutionExile {
        object: game.object_ref(theirs),
    };
    reject(&mut game, illegal);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(declined.object_view(ours).zone, Zone::Graveyard);
    let choice = Action::SelectResolutionExile {
        object: game.object_ref(ours),
    };
    act(&mut game, choice);
    settle(&mut game);
    assert_eq!(game.object_view(ours).zone, Zone::Exile);
    let token_id = game.controlled_token_ids(PLAYER).next().unwrap();
    let token = game.object_view(token_id);
    assert_eq!((token.colors, token.power, token.toughness), (4, 4, 4));
    assert!(token.has_subtype("Zombie"));
    assert!(!token.has_subtype("Angel"));
    assert!(
        token
            .keywords
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert_eq!(game.object_mana_value(token_id), 5);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.keywords(token_id).contains(Keywords::HASTE));
    assert!(game.keywords(token_id).contains(Keywords::FLYING));
}

#[test]
fn dagger_equips_own_creatures_gives_power_and_queues_one_afflict_for_two_blockers() {
    let mut game = scenario(PLAYER);
    let dagger = put(&mut game, PLAYER, "Dagger of the Worthy", Zone::Hand);
    let attacker = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, OPPONENT, "Giant Spider", Zone::Battlefield);
    let second = put(&mut game, OPPONENT, "Giant Spider", Zone::Battlefield);
    cast(&mut game, dagger, None);
    settle(&mut game);
    act(&mut game, announce_ability(dagger, 0));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (4, 2));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    resolve_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    resolve_pair(&mut game);
    for blocker in [first, second] {
        act(&mut game, Action::Block { blocker, attacker });
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    resolve_pair(&mut game);
    assert_eq!(game.state.players[OPPONENT.index()].life, 19);
    assert_eq!(game.object_view(attacker).damage, 0);
}

#[test]
fn visage_searches_only_its_named_card_and_produces_blue_black_or_red() {
    let mut game = scenario(PLAYER);
    let visage = put(&mut game, PLAYER, "Visage of Bolas", Zone::Hand);
    let exact_bolas = put(
        &mut game,
        PLAYER,
        "Nicol Bolas, the Deceiver",
        Zone::Graveyard,
    );
    let other_bolas = put(
        &mut game,
        PLAYER,
        "Nicol Bolas, Dragon-God",
        Zone::Graveyard,
    );
    cast(&mut game, visage, None);
    resolve_pair(&mut game);
    resolve_pair(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: other_bolas });
    act(&mut game, Action::ChooseSearch { card: exact_bolas });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(exact_bolas).zone, Zone::Hand);
    assert_eq!(game.object_view(other_bolas).zone, Zone::Graveyard);
    for color in [1, 2, 3] {
        let mut branch = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        let previous = branch.state.players[PLAYER.index()].mana[color];
        produce(&mut branch, visage, 0, production);
        assert_eq!(
            branch.state.players[PLAYER.index()].mana[color],
            previous + 1
        );
    }
}
