//! Green and multicolor spells and Kiora's three loyalty abilities.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn loyalty(game: &mut Game, walker: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: walker,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn cast_kiora(game: &mut Game, player: Player) -> CardId {
    let kiora = put(game, player, "Kiora, Master of the Depths", Zone::Hand);
    cast(game, kiora, None);
    settle(game);
    assert_eq!(game.counter_count(kiora, CounterKind::Loyalty), 4);
    kiora
}

#[test]
fn bring_to_light_searches_at_the_paid_color_ceiling_and_casts_the_exact_card() {
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let [creature, instant, exact_ceiling, too_expensive, wrong_kind] = [
        "Grizzly Bears",
        "Shock",
        "Divination",
        "Day of Judgment",
        "Bone Saw",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let spell = put(&mut game, player, "Bring to Light", Zone::Hand);
    let payment = [0, 1, 0, 1, 2, 1];
    game.state.players[player.index()].mana = payment;
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::PayCosts { payment });
    passes(&mut game);
    assert!(game.observe(player).search_choice.is_some());
    assert!(game.observe(enemy).search_choice.is_none());
    for card in [creature, instant, exact_ceiling] {
        assert!(
            game.legal_actions()
                .contains(&Action::ChooseSearch { card })
        );
    }
    for card in [too_expensive, wrong_kind] {
        reject(&mut game, Action::ChooseSearch { card });
    }

    let rng = game.state.rng;
    let mut miss = game.clone();
    act(&mut miss, Action::FinishSearch);
    assert_ne!(miss.state.rng, rng);
    assert_eq!(miss.object_view(instant).zone, Zone::Library);
    assert!(miss.observe(player).resolution_free_casts.is_none());

    act(&mut game, Action::ChooseSearch { card: instant });
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng);
    assert_eq!(game.object_view(instant).zone, Zone::Exile);
    assert!(
        game.observe(enemy)
            .objects
            .iter()
            .any(|object| object.id == instant)
    );
    let free = Action::CastExiledDuringResolution {
        object: game.object_ref(instant),
        face: CastFace::Normal,
    };
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    reject(&mut decline, free.clone());
    assert_eq!(decline.object_view(instant).zone, Zone::Exile);

    act(&mut game, free);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    act(&mut game, Action::PayCosts { payment: [0; 6] });
    let cast = game.state.stack.last().unwrap();
    assert_eq!(cast.cast.unwrap().method, CastMethod::Free);
    assert_eq!(cast.source.unwrap().id, instant);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[enemy.index()].life, 18);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
}

#[test]
fn kiora_untaps_optional_groups_and_reveals_four_for_creatures_and_lands() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let kiora = cast_kiora(&mut game, player);
    let land = put(&mut game, enemy, "Forest", Zone::Battlefield);
    let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    for id in [land, creature] {
        game.state.objects[id as usize].tapped = true;
    }
    let top = ["Island", "Bear Cub", "Mountain", "Opt"]
        .map(|name| put(&mut game, player, name, Zone::Library));

    let mut both = game.clone();
    loyalty(&mut both, kiora, 0);
    reject(&mut both, target(land));
    act(&mut both, target(creature));
    act(&mut both, target(land));
    if both.legal_actions().contains(&Action::FinishTargets) {
        act(&mut both, Action::FinishTargets);
    }
    if matches!(both.state.pending, Pending::PayCosts { .. }) {
        pay(&mut both);
    }
    settle(&mut both);
    assert_eq!(both.counter_count(kiora, CounterKind::Loyalty), 5);
    for id in [land, creature] {
        assert!(!both.object_view(id).tapped);
    }

    let mut neither = game.clone();
    loyalty(&mut neither, kiora, 0);
    act(&mut neither, Action::FinishTargets);
    act(&mut neither, Action::FinishTargets);
    if matches!(neither.state.pending, Pending::PayCosts { .. }) {
        pay(&mut neither);
    }
    settle(&mut neither);
    assert_eq!(neither.counter_count(kiora, CounterKind::Loyalty), 5);
    for id in [land, creature] {
        assert!(neither.object_view(id).tapped);
    }

    let mut no_eligible = game.clone();
    let revealed = ["Opt", "Divination", "Shock", "Bone Saw"]
        .map(|name| put(&mut no_eligible, player, name, Zone::Library));
    loyalty(&mut no_eligible, kiora, 1);
    if matches!(no_eligible.state.pending, Pending::PayCosts { .. }) {
        pay(&mut no_eligible);
    }
    settle(&mut no_eligible);
    assert_eq!(no_eligible.hand_count(player), 0);
    assert_eq!(no_eligible.counter_count(kiora, CounterKind::Loyalty), 2);
    let public = no_eligible.observe(enemy).zone_reveals;
    assert_eq!(public.len(), 4);
    for id in revealed {
        let object = no_eligible.object_view(id);
        assert_eq!(object.zone, Zone::Graveyard);
        assert!(public.iter().any(|event| {
            event.card == object.card && event.from == Zone::Library && event.owner == player
        }));
    }

    loyalty(&mut game, kiora, 1);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    passes(&mut game);
    let visible = game.observe(enemy).library_selection.unwrap();
    assert!(visible.public);
    assert_eq!(visible.remaining.len(), 4);
    let [first_land, bear, other_land, instant] = top;
    act(&mut game, Action::SelectLibrary { card: first_land });
    reject(&mut game, Action::SelectLibrary { card: other_land });
    reject(&mut game, Action::SelectLibrary { card: instant });
    act(&mut game, Action::SelectLibrary { card: bear });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.counter_count(kiora, CounterKind::Loyalty), 2);
    for card in [first_land, bear] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            game.observe(enemy)
                .known_hand
                .contains(&game.object_ref(card))
        );
    }
    for card in [other_land, instant] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn kioras_emblem_gives_each_of_the_three_octopuses_its_own_optional_fight() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let kiora = cast_kiora(&mut game, player);
    game.add_counter(kiora, CounterKind::Loyalty, 5);
    let targets = ["Hill Giant", "Serra Angel", "Bear Cub"]
        .map(|name| put(&mut game, enemy, name, Zone::Battlefield));
    loyalty(&mut game, kiora, 2);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    passes(&mut game);

    let emblem = Card::from_catalogue_id(18697);
    assert!(game.observe(player).objects.iter().any(|object| {
        object.card == emblem && object.zone == Zone::Command && object.controller == player
    }));
    let octopuses: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(octopuses.len(), 3);
    for token in &octopuses {
        let view = game.object_view(*token);
        assert_eq!(view.card, Card::from_catalogue_id(18395));
        assert_eq!(view.colors, colors::BLUE);
        assert!(view.has_subtype("Octopus"));
        assert_eq!(stats(&game, *token), (8, 8));
    }
    for recipient in targets {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        act(&mut game, target(recipient));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
    }
    assert_eq!(game.state.stack.len(), 3);
    let [first, second, skipped] = targets;
    for accept in [false, true, true] {
        passes(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
    }
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(skipped).zone, Zone::Battlefield);
    let mut damage = octopuses
        .into_iter()
        .map(|token| game.object_view(token).damage)
        .collect::<Vec<_>>();
    damage.sort_unstable();
    assert_eq!(damage, [0, 3, 4]);
}

#[test]
fn greenwarden_recovers_on_entry_then_exiles_its_exact_death_card_to_recover_again() {
    let player = Player::P0;
    let mut game = scenario(player);
    let [first, second] =
        ["Forest", "Shock"].map(|name| put(&mut game, player, name, Zone::Graveyard));
    let foreign = put(&mut game, player.other(), "Island", Zone::Graveyard);
    let source = put(&mut game, player, "Greenwarden of Murasa", Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    reject(&mut game, target(foreign));
    act(&mut game, target(first));
    passes(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(first).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);

    let wrath = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, wrath, None);
    passes(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(game.legal_actions().contains(&target(source)));
    act(&mut game, target(second));

    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    passes(&mut stale);
    let accept = Action::ChooseOptional { accept: true };
    if stale.legal_actions().contains(&accept) {
        act(&mut stale, accept.clone());
    }
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(second).zone, Zone::Graveyard);

    passes(&mut game);
    act(&mut game, accept);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
}

#[test]
fn converge_counts_distinct_colors_without_counting_colorless_or_repeated_mana() {
    let player = Player::P1;
    let mut game = scenario(player);
    let [infuse, wanderer, elf] = [
        "Infuse with the Elements",
        "Woodland Wanderer",
        "Skyrider Elf",
    ]
    .map(|name| put(&mut game, player, name, Zone::Hand));
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let two_colors = [0, 2, 0, 0, 1, 1];
    game.state.players[player.index()].mana = two_colors;

    let mut spell = game.clone();
    act(&mut spell, Action::AnnounceCast { card: infuse });
    act(&mut spell, target(bear));
    act(
        &mut spell,
        Action::PayCosts {
            payment: two_colors,
        },
    );
    settle(&mut spell);
    assert_eq!(stats(&spell, bear), (4, 4));
    assert!(spell.keywords(bear).contains(Keywords::TRAMPLE));
    spell.finish_cleanup();
    assert_eq!(stats(&spell, bear), (4, 4));
    assert!(!spell.keywords(bear).contains(Keywords::TRAMPLE));

    let mut woodland = game.clone();
    act(&mut woodland, Action::AnnounceCast { card: wanderer });
    act(
        &mut woodland,
        Action::PayCosts {
            payment: two_colors,
        },
    );
    settle(&mut woodland);
    let expected = Keywords::VIGILANCE.union(Keywords::TRAMPLE);
    assert_eq!(stats(&woodland, wanderer), (4, 4));
    assert!(woodland.keywords(wanderer).contains(expected));

    let mut direct = game.clone();
    direct.move_object(wanderer, Zone::Battlefield);
    assert_eq!(stats(&direct, wanderer), (2, 2));

    for (x, payment, counted) in [(0, [0, 1, 0, 0, 1, 0], 2), (2, [0, 1, 0, 1, 1, 1], 3)] {
        let mut skyrider = game.clone();
        skyrider.state.players[player.index()].mana = payment;
        act(&mut skyrider, Action::AnnounceCast { card: elf });
        act(&mut skyrider, Action::ChooseX { value: x });
        act(&mut skyrider, Action::PayCosts { payment });
        assert_eq!(skyrider.state.stack.last().unwrap().x, Some(x));
        settle(&mut skyrider);
        assert_eq!(stats(&skyrider, elf), (counted, counted));
        assert!(skyrider.keywords(elf).contains(Keywords::FLYING));
    }
}

#[test]
fn sylvan_scrying_selects_nonbasic_land_and_reveals_the_card_taken_to_hand() {
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, player, "Hallowed Fountain", Zone::Library);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let spell = put(&mut game, player, "Sylvan Scrying", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.observe(enemy).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: creature });
    act(&mut game, Action::ChooseSearch { card: land });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert!(
        game.observe(enemy)
            .known_hand
            .contains(&game.object_ref(land))
    );
}

#[test]
fn selecting_both_brutal_expulsion_modes_grants_two_riku_choices() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let riku = put(&mut game, player, "Riku of Many Paths", Zone::Battlefield);
    let expulsion = put(&mut game, player, "Brutal Expulsion", Zone::Hand);
    let bounced = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let damaged = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: expulsion });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(&mut game, target(bounced));
    act(&mut game, target(damaged));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);

    // Grow Riku and create a Bird with its two-mode cast trigger.
    act(&mut game, Action::ChooseMode { mode: 6 });
    settle(&mut game);
    assert_eq!(game.counter_count(riku, CounterKind::PlusOne), 1);
    assert!(game.keywords(riku).contains(Keywords::TRAMPLE));
    assert_eq!(
        game.controlled_token_ids(player)
            .filter(|id| game.has_subtype(*id, "Bird"))
            .count(),
        1
    );
    assert_eq!(game.object_view(bounced).zone, Zone::Hand);
    assert_eq!(game.object_view(damaged).zone, Zone::Exile);
}

#[test]
fn brutal_expulsion_returns_an_uncounterable_spell_and_exiles_even_after_prevented_damage() {
    let player = Player::P0;
    let enemy = player.other();
    let mut response = scenario(enemy);
    let ceratops = put(&mut response, enemy, "Shifting Ceratops", Zone::Hand);
    let expulsion = put(&mut response, player, "Brutal Expulsion", Zone::Hand);
    cast(&mut response, ceratops, None);
    act(&mut response, Action::Pass);
    act(&mut response, Action::AnnounceCast { card: expulsion });
    act(&mut response, Action::ChooseMode { mode: 0 });
    act(
        &mut response,
        Action::ChooseTarget {
            target: Target::Spell(ceratops),
        },
    );
    pay(&mut response);
    assert_eq!(response.object_view(expulsion).colors, 0);
    settle(&mut response);
    assert_eq!(response.object_view(ceratops).zone, Zone::Hand);

    let mut game = scenario(player);
    let expulsion = put(&mut game, player, "Brutal Expulsion", Zone::Hand);
    let bear = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let passage = put(&mut game, enemy, "Safe Passage", Zone::Hand);
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: expulsion });
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    act(&mut game, target(bear));
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, passage, None);
    settle(&mut game);
    assert_eq!(game.object_view(bear).damage, 0);
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    cast(&mut game, murder, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
}

#[test]
fn plated_crusher_has_trample_and_allows_its_own_controllers_target() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let crusher = put(&mut game, player, "Plated Crusher", Zone::Hand);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    let murder = put(&mut game, enemy, "Murder", Zone::Hand);
    cast(&mut game, crusher, None);
    settle(&mut game);
    let expected = Keywords::TRAMPLE.union(Keywords::HEXPROOF);
    assert!(game.keywords(crusher).contains(expected));
    assert_eq!(stats(&game, crusher), (7, 6));
    let mut hostile = game.clone();
    act(&mut hostile, Action::Pass);
    reject(&mut hostile, Action::AnnounceCast { card: murder });
    cast(&mut game, growth, Some(Target::Card(crusher)));
    settle(&mut game);
    assert_eq!(stats(&game, crusher), (10, 9));
}
