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
    game.prepare_triggers();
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
    let card = game.observe(P).library_choice.unwrap().remaining[0].id;
    act(
        &mut game,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Top,
        },
    );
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

fn pass_to_attackers(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
}

fn take_loyalty(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    if let Some(action) = game.legal_actions().into_iter().find(|action| {
        matches!(action, Action::Activate { card: source, ability: slot, target: actual, .. }
            if *source == card && *slot == ability && *actual == target)
    }) {
        act(game, action);
    } else {
        act(
            game,
            Action::AnnounceActivate {
                card,
                ability,
                counter_payment: Counters::default(),
            },
        );
        if let Some(target) = target {
            choose_target(game, target);
        }
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    }
    settle(game);
}

fn play_embalm(game: &mut Game, source: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    pass_pair(game);
}

#[test]
fn trials_resolve_and_return_when_your_cartouche_enters() {
    for name in ["Trial of Knowledge", "Trial of Solidarity"] {
        let mut game = scenario(P);
        let bearer = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let old_card = put(&mut game, P, "Forest", Zone::Hand);
        let trial = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, trial, None);
        pass_pair(&mut game);
        if name == "Trial of Knowledge" {
            pass_pair(&mut game);
            act(&mut game, Action::Discard { card: old_card });
            assert_eq!(game.object_view(old_card).zone, Zone::Graveyard);
            assert_eq!(game.hand_count(P), 3);
        } else {
            settle(&mut game);
            assert_eq!(stats(&game, bearer), (4, 3));
            assert!(game.keywords(bearer).contains(Keywords::VIGILANCE));
        }
        let cartouche = put(&mut game, P, "Cartouche of Solidarity", Zone::Hand);
        cast(&mut game, cartouche, Some(Target::Card(bearer)));
        pass_pair(&mut game);
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(trial).zone, Zone::Hand);
    }
}

#[test]
fn curator_haven_sentinels_and_zenith_observe_a_real_cycle() {
    for name in [
        "Curator of Mysteries",
        "Drake Haven",
        "Hekma Sentinels",
        "Zenith Seeker",
    ] {
        let mut game = scenario(P);
        let source = play(&mut game, P, name, None);
        let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let cycle = put(&mut game, P, "Desert Cerodon", Zone::Hand);
        activation(&mut game, cycle, None);
        match name {
            "Curator of Mysteries" => {
                pass_pair(&mut game);
                let card = game.observe(P).library_choice.unwrap().remaining[0].id;
                assert!(game.observe(P.other()).library_choice.is_none());
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Top,
                    },
                );
            }
            "Drake Haven" => {
                pass_pair(&mut game);
                choose(&mut game, |action| {
                    matches!(action, Action::PayResolutionMana { .. })
                });
                let drake = game.controlled_token_ids(P).next().unwrap();
                assert_eq!(stats(&game, drake), (2, 2));
                assert!(game.keywords(drake).contains(Keywords::FLYING));
                assert!(game.object_view(drake).has_subtype("Drake"));
            }
            "Hekma Sentinels" => {
                settle(&mut game);
                assert_eq!(stats(&game, source), (3, 4));
            }
            "Zenith Seeker" => {
                choose_target(&mut game, Target::Card(recipient));
                settle(&mut game);
                assert!(game.keywords(recipient).contains(Keywords::FLYING));
            }
            _ => unreachable!(),
        }
        settle(&mut game);
        assert_eq!(game.object_view(cycle).zone, Zone::Graveyard);
        assert_eq!(game.hand_count(P), 1);
    }
}

#[test]
fn glyph_keeper_counters_only_the_first_spell_and_labyrinth_guardian_sacrifices() {
    for name in ["Glyph Keeper", "Labyrinth Guardian"] {
        let mut game = scenario(P);
        let source = play(&mut game, P, name, None);
        let first = play(&mut game, P, "Giant Growth", Some(Target::Card(source)));
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        if name == "Glyph Keeper" {
            assert_eq!(stats(&game, source), (5, 3));
            play(&mut game, P, "Giant Growth", Some(Target::Card(source)));
            assert_eq!(stats(&game, source), (8, 6));
        } else {
            assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn exert_attackers_resolve_their_individual_rewards() {
    for (name, body, reward) in [
        ("Glory-Bound Initiate", (4, 4), Keywords::LIFELINK),
        ("Gust Walker", (3, 3), Keywords::FLYING),
        ("Rhet-Crop Spearmaster", (4, 1), Keywords::FIRST_STRIKE),
        ("Tah-Crop Elite", (3, 3), Keywords::FLYING),
        ("Devoted Crop-Mate", (3, 2), Keywords::NONE),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let recover = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
        let invalid = put(&mut game, P, "Hill Giant", Zone::Graveyard);
        pass_to_attackers(&mut game);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::ChooseAttackExert { exert: true });
        if name == "Devoted Crop-Mate" {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(invalid),
                },
            );
            choose_target(&mut game, Target::Card(recover));
        }
        settle(&mut game);
        assert_eq!(stats(&game, source), body);
        assert!(game.keywords(source).contains(reward));
        assert_eq!(
            stats(&game, other),
            if name == "Tah-Crop Elite" {
                (3, 3)
            } else {
                (2, 2)
            }
        );
        assert_eq!(
            game.object_view(recover).zone,
            if name == "Devoted Crop-Mate" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn gods_and_river_serpent_observe_their_attack_thresholds() {
    for (name, fixture, zone, threshold) in [
        ("Kefnet the Mindful", "Forest", Zone::Hand, 7),
        ("Oketra the True", "Grizzly Bears", Zone::Battlefield, 3),
        ("River Serpent", "Forest", Zone::Graveyard, 5),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        for _ in 1..threshold {
            put(&mut game, P, fixture, zone);
        }
        put(&mut game, P.other(), fixture, zone);
        pass_to_attackers(&mut game);
        reject(&mut game, Action::Attack { card: source });
        put(&mut game, P, fixture, zone);
        act(&mut game, Action::Attack { card: source });
    }
}

#[test]
fn gods_draw_return_a_land_and_create_a_vigilant_warrior() {
    let mut game = scenario(P);
    let kefnet = play(&mut game, P, "Kefnet the Mindful", None);
    let oketra = play(&mut game, P, "Oketra the True", None);
    let land = put(&mut game, P, "Plains", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Plains", Zone::Battlefield);
    activation(&mut game, kefnet, None);
    pass_pair(&mut game);
    assert_eq!(game.hand_count(P), 1);
    let invalid = game.object_ref(enemy);
    let object = game.object_ref(land);
    reject(&mut game, Action::ChooseEffectObject { object: invalid });
    act(&mut game, Action::ChooseEffectObject { object });
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    activation(&mut game, oketra, None);
    settle(&mut game);
    let warrior = game.controlled_token_ids(P).next().unwrap();
    assert!(game.object_view(warrior).has_subtype("Warrior"));
    assert!(game.keywords(warrior).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, warrior), (1, 1));
}

#[test]
fn gideon_defends_animates_and_allows_companion_to_untap() {
    let mut game = scenario(P);
    let companion = play(&mut game, P, "Companion of the Trials", None);
    let target = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Universal Automaton", Zone::Battlefield);
    let opposing_gideon = put(
        &mut game,
        P.other(),
        "Gideon, Martial Paragon",
        Zone::Battlefield,
    );
    game.add_counter(opposing_gideon, CounterKind::Loyalty, 5);
    game.state.objects[target as usize].tapped = true;
    let announce = Action::AnnounceActivate {
        card: companion,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce);
    let gideon = play(&mut game, P, "Gideon of the Trials", None);
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 3);
    let mut prevent = game.clone();
    let source = put(
        &mut prevent,
        P.other(),
        "Prodigal Pyromancer",
        Zone::Battlefield,
    );
    take_loyalty(&mut prevent, gideon, 0, Some(Target::Card(source)));
    assert_eq!(prevent.counter_count(gideon, CounterKind::Loyalty), 4);
    act(&mut prevent, Action::Pass);
    activation(&mut prevent, source, Some(Target::Player(P)));
    settle(&mut prevent);
    assert_eq!(life(&prevent, P), 20);

    let mut animate = game.clone();
    take_loyalty(&mut animate, gideon, 1, None);
    assert_eq!(stats(&animate, gideon), (4, 4));
    assert!(animate.object_view(gideon).has_subtype("Human"));
    assert!(animate.keywords(gideon).contains(Keywords::INDESTRUCTIBLE));
    let damage = put(&mut animate, P, "Shock", Zone::Hand);
    cast(&mut animate, damage, Some(Target::Card(gideon)));
    settle(&mut animate);
    assert_eq!(animate.counter_count(gideon, CounterKind::Loyalty), 3);
    assert_eq!(animate.object_view(gideon).damage, 0);

    take_loyalty(&mut game, gideon, 2, None);
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|object| object.zone == Zone::Command
                && object.emblem.is_some()
                && object.controller == P)
    );
    activation(&mut game, companion, Some(Target::Card(target)));
    settle(&mut game);
    assert!(!game.object_view(target).tapped);
}

#[test]
fn intervention_names_a_card_and_protects_its_controllers_permanents() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Gideon's Intervention", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let same_name = put(&mut game, P.other(), "Shock", Zone::Hand);
    let different = put(&mut game, P.other(), "Lightning Strike", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CardName(rustmage::CardName::from_name("Shock").unwrap()),
        },
    );
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    let own = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, own, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: same_name });
    cast(&mut game, different, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn gideons_resolve_buffs_its_creatures_and_finds_martial_paragon() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let wrong = put(&mut game, P, "Serra Angel", Zone::Graveyard);
    let paragon = put(&mut game, P, "Gideon, Martial Paragon", Zone::Graveyard);
    let source = put(&mut game, P, "Gideon's Resolve", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: paragon });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(paragon).zone, Zone::Hand);
    assert_eq!(stats(&game, own), (3, 3));
    assert_eq!(stats(&game, opponent), (2, 2));
}

#[test]
fn lay_claim_changes_control_of_a_land_until_it_leaves() {
    let mut game = scenario(P);
    let land = put(&mut game, P.other(), "Island", Zone::Battlefield);
    let aura = play(&mut game, P, "Lay Claim", Some(Target::Card(land)));
    assert_eq!(game.object_view(land).owner, P.other());
    assert_eq!(game.object_view(land).controller, P);
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(game.object_view(land).controller, P.other());
}

#[test]
fn attendants_cycle_and_embalm_and_vizier_copies_with_exact_exceptions() {
    let mut game = scenario(P);
    let attendant = put(&mut game, P, "Oketra's Attendant", Zone::Hand);
    activation(&mut game, attendant, None);
    settle(&mut game);
    assert_eq!(game.object_view(attendant).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(P), 1);
    play_embalm(&mut game, attendant, 1);
    settle(&mut game);
    let bird = game.controlled_token_ids(P).next().unwrap();
    assert!(game.object_view(bird).has_subtype("Zombie"));
    assert!(game.keywords(bird).contains(Keywords::FLYING));
    assert_eq!(stats(&game, bird), (3, 3));

    let mut game = scenario(P);
    let source = put(&mut game, P, "Vizier of Many Faces", Zone::Hand);
    let donor = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let selected = Some(game.object_ref(donor));
    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryCopy { object: selected });
    assert_eq!(game.object_view(source).name, "Grizzly Bears");
    assert!(!game.object_view(source).has_subtype("Zombie"));
    play(&mut game, P, "Murder", Some(Target::Card(source)));
    play_embalm(&mut game, source, 0);
    act(&mut game, Action::ChooseEntryCopy { object: selected });
    settle(&mut game);
    let copy = game.controlled_token_ids(P).next().unwrap();
    assert_eq!(game.object_view(copy).name, "Grizzly Bears");
    assert!(game.object_view(copy).has_subtype("Zombie"));
    assert_eq!(
        game.object_view(copy).colors,
        1 << ChoiceColor::White.index()
    );
    assert_eq!(game.object_mana_value(copy), 0);
}

#[test]
fn sacred_excavation_returns_up_to_two_cyclers_from_its_owners_graveyard() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Sacred Excavation", Zone::Hand);
    let first = put(&mut game, P, "Desert Cerodon", Zone::Graveyard);
    let second = put(&mut game, P, "Oketra's Attendant", Zone::Graveyard);
    let normal = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let opposing = put(&mut game, P.other(), "Desert Cerodon", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    for card in [normal, opposing] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    choose_target(&mut game, Target::Card(second));
    pay(&mut game);
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn open_into_wonder_grants_unblockability_and_combat_damage_draw() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Open into Wonder", Zone::Hand);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::ChooseX { value: 1 });
    choose_target(&mut game, Target::Card(recipient));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(recipient).contains(Keywords::CANT_BE_BLOCKED));
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: recipient });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    if game.state.pending == Pending::Blockers {
        reject(
            &mut game,
            Action::Block {
                blocker,
                attacker: recipient,
            },
        );
        act(&mut game, Action::FinishBlockers);
    }
    for _ in 0..12 {
        if game.hand_count(P) == 1 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(life(&game, P.other()), 18);
    assert_eq!(game.hand_count(P), 1);
}

#[test]
fn temmet_at_combat_grows_an_owned_creature_token_and_prevents_blocks() {
    let mut game = scenario(P);
    play(&mut game, P, "Temmet, Vizier of Naktamun", None);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    play(&mut game, P, "Raise the Alarm", None);
    let token = game.controlled_token_ids(P).next().unwrap();
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    choose_target(&mut game, Target::Card(token));
    settle(&mut game);
    assert_eq!(stats(&game, token), (2, 2));
    assert!(game.keywords(token).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn trueheart_blocks_two_and_time_to_reflect_needs_a_zombie_partner() {
    let mut game = scenario(P.other());
    let blocker = put(&mut game, P, "Trueheart Duelist", Zone::Battlefield);
    let zombie = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    let attackers = ["Grizzly Bears", "Hill Giant", "Bear Cub", "Centaur Courser"]
        .map(|name| put(&mut game, P.other(), name, Zone::Battlefield));
    let reflect = put(&mut game, P, "Time to Reflect", Zone::Hand);
    let plains = put(&mut game, P, "Plains", Zone::Battlefield);
    pass_to_attackers(&mut game);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    for attacker in attackers[..2].iter().copied() {
        act(&mut game, Action::Block { blocker, attacker });
    }
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: attackers[2],
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: zombie,
            attacker: attackers[2],
        },
    );
    act(&mut game, Action::FinishBlockers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: plains });
    act(&mut game, Action::AnnounceCast { card: reflect });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attackers[0]),
        },
    );
    choose_target(&mut game, Target::Card(attackers[2]));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(attackers[2]).zone, Zone::Exile);
}

#[test]
fn vizier_of_deferment_blinks_a_combatant_until_the_end_step() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let vizier = put(&mut game, P, "Vizier of Deferment", Zone::Hand);
    let plains = [(); 3].map(|_| put(&mut game, P, "Plains", Zone::Battlefield));
    pass_to_attackers(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    for card in plains {
        act(&mut game, Action::TapMana { card });
    }
    let original = game.object_ref(attacker);
    cast(&mut game, vizier, None);
    pass_pair(&mut game);
    choose_target(&mut game, Target::Card(attacker));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(attacker).zone, Zone::Exile);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(attacker), original);
}

#[test]
fn martial_paragon_untaps_and_grows_its_creatures_animates_and_taps_enemies() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let untapped = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    game.state.objects[own as usize].tapped = true;
    let gideon = play(&mut game, P, "Gideon, Martial Paragon", None);
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 5);

    let mut plus = game.clone();
    take_loyalty(&mut plus, gideon, 0, None);
    assert_eq!(plus.counter_count(gideon, CounterKind::Loyalty), 7);
    assert!(!plus.object_view(own).tapped);
    assert_eq!(stats(&plus, own), (3, 3));
    assert_eq!(stats(&plus, untapped), (3, 3));
    assert_eq!(stats(&plus, enemy), (2, 2));

    let mut animate = game.clone();
    take_loyalty(&mut animate, gideon, 1, None);
    assert_eq!(stats(&animate, gideon), (5, 5));
    assert!(animate.object_view(gideon).has_subtype("Soldier"));
    assert!(animate.keywords(gideon).contains(Keywords::INDESTRUCTIBLE));
    play(&mut animate, P, "Shock", Some(Target::Card(gideon)));
    assert_eq!(animate.counter_count(gideon, CounterKind::Loyalty), 5);
    assert_eq!(animate.object_view(gideon).damage, 0);

    game.add_counter(gideon, CounterKind::Loyalty, 6);
    take_loyalty(&mut game, gideon, 2, None);
    assert_eq!(game.counter_count(gideon, CounterKind::Loyalty), 1);
    assert_eq!(stats(&game, own), (4, 4));
    assert_eq!(stats(&game, untapped), (4, 4));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(game.object_view(enemy).tapped);
}
