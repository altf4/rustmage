//! Played evidence for the Amonkhet white and blue definitions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn play(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let source = put(game, player, name, Zone::Hand);
    cast(game, source, target);
    settle(game);
    source
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn enters_target(game: &mut Game, player: Player, name: &str, target: Target) -> CardId {
    let source = put(game, player, name, Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    choose_target(game, target);
    pass_pair(game);
    source
}

fn activation(game: &mut Game, source: CardId, target: Option<Target>) {
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    if game.legal_actions().contains(&announce) {
        act(game, announce);
        if let Some(target) = target {
            choose_target(game, target);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    } else {
        choose(game, |action| {
            matches!(action, Action::Activate {
            card, ability: 0, target: actual, ..
        } if *card == source && *actual == target)
        });
    }
}

fn split(game: &mut Game, source: CardId, half: SplitHalf, target: Option<Target>) {
    act(
        game,
        Action::AnnounceSplit {
            card: source,
            half,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if let Some(target) = target {
        choose_target(game, target);
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn token_count(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == player && object.is_token()
        })
        .count()
}

#[test]
fn angel_of_sanctions_exiles_until_the_exact_source_leaves() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let target = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
        let source = enters_target(&mut game, P, "Angel of Sanctions", Target::Card(target));
        act(&mut game, Action::ChooseOptional { accept });
        assert_eq!(
            game.object_view(target).zone,
            if accept {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
        play(&mut game, P, "Murder", Some(Target::Card(source)));
        assert_eq!(game.object_view(target).zone, Zone::Battlefield);
        assert_eq!(game.object_view(target).controller, P.other());
    }
}

#[test]
fn angler_drake_has_an_optional_creature_bounce() {
    for accept in [false, true] {
        let mut game = scenario(P);
        let target = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
        let source = enters_target(&mut game, P, "Angler Drake", Target::Card(target));
        act(&mut game, Action::ChooseOptional { accept });
        assert!(game.keywords(source).contains(Keywords::FLYING));
        assert_eq!(stats(&game, source), (4, 4));
        assert_eq!(
            game.object_view(target).zone,
            if accept {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn procession_and_wind_guide_apply_to_friendly_creature_tokens() {
    let mut game = scenario(P);
    play(&mut game, P, "Anointed Procession", None);
    play(&mut game, P, "Aven Wind Guide", None);
    let outsider = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Raise the Alarm", Zone::Hand);
    let own = put(&mut game, P, "Raise the Alarm", Zone::Hand);
    cast(&mut game, own, None);
    act(&mut game, Action::Pass);
    cast(&mut game, enemy, None);
    settle(&mut game);
    assert_eq!(token_count(&game, P), 4);
    assert_eq!(token_count(&game, P.other()), 2);
    for object in game.observe(P).objects {
        if object.zone == Zone::Battlefield && object.is_token() {
            assert_eq!(
                game.keywords(object.reference.card)
                    .contains(Keywords::FLYING.union(Keywords::VIGILANCE)),
                object.controller == P,
            );
        }
    }
    assert!(!game.keywords(outsider).contains(Keywords::FLYING));
}

#[test]
fn approach_returns_seventh_and_a_second_actual_cast_wins() {
    let mut game = scenario(P);
    let first = play(&mut game, P, "Approach of the Second Sun", None);
    assert_eq!(life(&game, P), 27);
    assert_eq!(
        game.state.players[P.index()].library.iter().rev().nth(6),
        Some(&first)
    );
    play(&mut game, P, "Approach of the Second Sun", None);
    assert_eq!(game.outcome(), Some(Outcome::Winner(P)));
}

#[test]
fn as_foretold_adds_time_and_reserves_its_zero_price_once() {
    let mut game = scenario(P);
    let foretold = play(&mut game, P, "As Foretold", None);
    game.begin_step(Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.counter_count(foretold, CounterKind::Time), 1);
    game.begin_step(Step::Main1);
    let opt = put(&mut game, P, "Opt", Zone::Hand);
    let other = put(&mut game, P, "Opt", Zone::Hand);
    let action = |game: &Game, card| Action::AnnounceCounterLimitedZeroCast {
        object: game.object_ref(card),
        provider: game.object_ref(foretold),
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let route = action(&game, opt);
    act(&mut game, route);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    act(&mut game, Action::FinishScry);
    settle(&mut game);
    let used = action(&game, other);
    reject(&mut game, used);
}

#[test]
fn aven_mindcensor_flashes_in_before_a_fetch_search() {
    let mut game = scenario(P.other());
    let fetch = put(&mut game, P.other(), "Evolving Wilds", Zone::Battlefield);
    let fifth = put(&mut game, P.other(), "Forest", Zone::Library);
    for _ in 0..4 {
        put(&mut game, P.other(), "Island", Zone::Library);
    }
    let source = put(&mut game, P, "Aven Mindcensor", Zone::Hand);
    activation(&mut game, fetch, None);
    act(&mut game, Action::Pass);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P.other()).search_choice.unwrap().cards.len(),
        4
    );
    assert!(game.observe(P).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: fifth });
    act(&mut game, Action::FinishSearch);
}

#[test]
fn cast_out_flashes_and_returns_a_nonland_permanent_when_removed() {
    let mut game = scenario(P.other());
    let target = put(&mut game, P.other(), "Mind Stone", Zone::Battlefield);
    act(&mut game, Action::Pass);
    let out = enters_target(&mut game, P, "Cast Out", Target::Card(target));
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    game.move_object(out, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).controller, P.other());
}

#[test]
fn censor_counters_a_spell_when_its_controller_declines_payment() {
    let mut game = scenario(P.other());
    let spell = put(&mut game, P.other(), "Raise the Alarm", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    let censor = put(&mut game, P, "Censor", Zone::Hand);
    cast(&mut game, censor, Some(Target::Spell(spell)));
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(token_count(&game, P.other()), 0);
}

#[test]
fn commit_places_nonland_second_and_memory_draws_seven_for_each_player() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Commit // Memory", Zone::Hand);
    let target = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    split(
        &mut game,
        source,
        SplitHalf::Left,
        Some(Target::Card(target)),
    );
    settle(&mut game);
    assert_eq!(
        game.state.players[P.other().index()]
            .library
            .iter()
            .rev()
            .nth(1),
        Some(&target)
    );
    let hand = [P, P.other()].map(|seat| put(&mut game, seat, "Grizzly Bears", Zone::Hand));
    split(&mut game, source, SplitHalf::Right, None);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    for (seat, old_card) in [P, P.other()].into_iter().zip(hand) {
        assert_eq!(game.hand_count(seat), 7);
        assert_eq!(game.object_view(old_card).owner, seat);
    }
}

#[test]
fn dusk_destroys_power_three_and_dawn_recovers_only_small_creatures() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Dusk // Dawn", Zone::Hand);
    let large = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let small = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let recover = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, P, "Forest", Zone::Graveyard);
    split(&mut game, source, SplitHalf::Left, None);
    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Graveyard);
    assert_eq!(game.object_view(small).zone, Zone::Battlefield);
    split(&mut game, source, SplitHalf::Right, None);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(game.object_view(recover).zone, Zone::Hand);
    assert_eq!(game.object_view(large).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn failure_returns_a_spell_and_comply_prohibits_the_chosen_name() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Failure // Comply", Zone::Hand);
    let spell = put(&mut game, P.other(), "Opt", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    split(
        &mut game,
        source,
        SplitHalf::Left,
        Some(Target::Spell(spell)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    split(&mut game, source, SplitHalf::Right, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(rustmage::CardName::from_name("Opt").unwrap()),
        },
    );
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: spell });
}

#[test]
fn perspectives_draws_three_and_enables_free_cycling_at_seven() {
    let mut game = scenario(P);
    let cycling = put(&mut game, P, "Desert Cerodon", Zone::Hand);
    for _ in 0..3 {
        put(&mut game, P, "Forest", Zone::Hand);
    }
    play(&mut game, P, "New Perspectives", None);
    assert_eq!(game.hand_count(P), 7);
    game.state.players[P.index()].mana = [0; 6];
    act(
        &mut game,
        Action::AnnounceActivate {
            card: cycling,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let view = game.observe(P);
    let free = view
        .cost_choices
        .iter()
        .find(|row| row.activation_route == Some(ActivationCostRoute::ZeroCycling))
        .unwrap();
    act(&mut game, Action::ChooseActivationCost { cost: free.index });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(cycling).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(P), 7);
}

#[test]
fn hekma_prevents_only_damage_to_its_controller_from_opposing_sources() {
    let mut game = scenario(P.other());
    put(&mut game, P, "Protection of the Hekma", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    play(&mut game, P.other(), "Shock", Some(Target::Player(P)));
    assert_eq!(life(&game, P), 19);
    play(&mut game, P.other(), "Shock", Some(Target::Card(own)));
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn vizier_reduces_one_counter_and_seraph_survives_destroy() {
    const COUNTERS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        enters: InitialCounters {
            minus_one: 2,
            plus_one: 0,
            loyalty: 0,
            stun: 0,
            lore: 0,
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNTERS)]);
    let mut game = scenario(P);
    play(&mut game, P, "Vizier of Remedies", None);
    let ours = play(&mut game, P, "Hill Giant", None);
    assert_eq!(game.counter_count(ours, CounterKind::MinusOne), 1);
    let seraph = play(&mut game, P, "Seraph of the Suns", None);
    play(&mut game, P, "Murder", Some(Target::Card(seraph)));
    assert_eq!(game.object_view(seraph).zone, Zone::Battlefield);
    assert!(
        game.keywords(seraph)
            .contains(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    );
}

#[test]
fn pull_from_tomorrow_draws_x_then_discards_even_at_zero() {
    for x in [0, 2] {
        let mut game = scenario(P);
        let source = put(&mut game, P, "Pull from Tomorrow", Zone::Hand);
        let discard = put(&mut game, P, "Grizzly Bears", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::Discard { card: discard });
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(game.hand_count(P), x as usize);
    }
}
