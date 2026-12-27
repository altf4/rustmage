//! Played Dominaria white chapters and Weatherlight combat choices.
use super::dom_cards_white_basics::{P, advance_to_choice, start_activation, target_card};
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn next_chapter(game: &mut Game) {
    game.begin_step(Step::Main1);
    game.give_priority();
    game.prepare_triggers();
}

fn knights(game: &Game) -> Vec<CardId> {
    game.observe(P)
        .objects
        .into_iter()
        .filter(|row| {
            row.card == Card::from_catalogue_id(5259)
                && row.zone == Zone::Battlefield
                && row.controller == P
                && row.is_token()
        })
        .map(|row| row.id)
        .collect()
}

#[test]
fn history_creates_distinct_vigilant_knights_and_boosts_the_existing_cohort() {
    let mut game = scenario(P);
    let saga = put(&mut game, P, "History of Benalia", Zone::Hand);
    let existing = put(&mut game, P, "Knight of New Benalia", Zone::Battlefield);
    let enemy = put(
        &mut game,
        P.other(),
        "Knight of New Benalia",
        Zone::Battlefield,
    );
    let nonknight = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    cast(&mut game, saga, None);
    settle(&mut game);
    let first = knights(&game);
    assert_eq!(first.len(), 1);
    assert_eq!(game.counter_count(saga, CounterKind::Lore), 1);

    next_chapter(&mut game);
    settle(&mut game);
    let first_two = knights(&game);
    assert_eq!(first_two.len(), 2);
    assert!(first_two.contains(&first[0]));
    assert_eq!(game.counter_count(saga, CounterKind::Lore), 2);
    for &knight in &first_two {
        let row = game.object_view(knight);
        assert!(row.has_subtype("Knight"));
        assert_eq!(row.colors, 1 << ChoiceColor::White.index());
        assert_eq!(stats(&game, knight), (2, 2));
        assert!(game.keywords(knight).contains(Keywords::VIGILANCE));
    }

    next_chapter(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    assert_eq!(knights(&game), first_two);
    for knight in first_two {
        assert_eq!(stats(&game, knight), (4, 3));
    }
    assert_eq!(stats(&game, existing), (5, 2));
    assert_eq!(stats(&game, enemy), (3, 1));
    assert_eq!(stats(&game, nonknight), (2, 2));
    let late = put(&mut game, P, "Knight of New Benalia", Zone::Hand);
    cast(&mut game, late, None);
    settle(&mut game);
    assert_eq!(stats(&game, late), (3, 1));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, existing), (3, 1));
}

fn land_choice(game: &Game, card: CardId) -> Action {
    Action::SelectLand {
        object: game.object_ref(card),
    }
}

#[test]
fn fall_destroys_both_land_cohorts_then_returns_exact_paired_choices() {
    let mut game = scenario(P);
    let opponent = P.other();
    let saga = put(&mut game, P, "Fall of the Thran", Zone::Hand);
    let garden = put(&mut game, P, "Temple Garden", Zone::Battlefield);
    let own = [
        spawn(&mut game, P, Card::Forest, Zone::Battlefield),
        spawn(&mut game, P, Card::Plains, Zone::Battlefield),
        spawn(&mut game, P, Card::Mountain, Zone::Battlefield),
    ];
    let foreign = [
        spawn(&mut game, opponent, Card::Island, Zone::Battlefield),
        spawn(&mut game, opponent, Card::Swamp, Zone::Battlefield),
        spawn(&mut game, opponent, Card::Forest, Zone::Battlefield),
    ];
    let creature = spawn(&mut game, opponent, Card::HillGiant, Zone::Battlefield);
    cast(&mut game, saga, None);
    settle(&mut game);
    for card in [garden].into_iter().chain(own).chain(foreign) {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    next_chapter(&mut game);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::EffectChoice { .. })
    });
    assert_eq!(game.actor(), Some(P));
    let opponent_first = land_choice(&game, foreign[0]);
    reject(&mut game, opponent_first.clone());
    for card in [garden, own[0]] {
        let action = land_choice(&game, card);
        act(&mut game, action);
    }
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.object_view(garden).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own[0]).zone, Zone::Graveyard);
    act(&mut game, opponent_first);
    let opponent_second = land_choice(&game, foreign[1]);
    act(&mut game, opponent_second);
    let receipt = game.state.entry_batch.as_ref().unwrap();
    let arrived = receipt
        .moves
        .iter()
        .map(|entry| (entry.before.id, entry.controller))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        arrived,
        std::collections::BTreeSet::from([
            (garden, P),
            (own[0], P),
            (foreign[0], opponent),
            (foreign[1], opponent),
        ])
    );
    act(&mut game, Action::ChooseEntryLife { pay: false });
    settle(&mut game);
    for card in [garden, own[0], foreign[0], foreign[1]] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    assert!(game.object_view(garden).tapped);

    next_chapter(&mut game);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::EffectChoice { .. })
    });
    for card in [own[1], own[2], foreign[2]] {
        let action = land_choice(&game, card);
        act(&mut game, action);
    }
    settle(&mut game);
    for card in [own[1], own[2], foreign[2]] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
}

#[test]
fn triumph_selects_current_controlled_greatest_power_and_grants_the_final_keywords() {
    let mut game = scenario(P);
    let saga = put(&mut game, P, "Triumph of Gerrard", Zone::Hand);
    let first = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let smaller = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = put(&mut game, P.other(), "Gigantosaurus", Zone::Battlefield);
    cast(&mut game, saga, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    for card in [smaller, enemy] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target_card(&mut game, first);
    settle(&mut game);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);

    let second = put(&mut game, P, "Colossal Dreadmaw", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    next_chapter(&mut game);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    target_card(&mut game, second);
    settle(&mut game);
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);

    next_chapter(&mut game);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    target_card(&mut game, second);
    settle(&mut game);
    let granted = Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::LIFELINK);
    assert!(game.keywords(second).contains(granted));
    assert!(!game.keywords(first).intersects(granted));
    assert_eq!(game.object_view(saga).zone, Zone::Graveyard);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.keywords(second).intersects(granted));
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 1);
}

#[test]
fn weatherlight_crews_for_three_and_reveals_one_historic_combat_find() {
    let mut game = scenario(P);
    let opponent = P.other();
    let ship = put(&mut game, P, "Weatherlight", Zone::Battlefield);
    let crew = put(&mut game, P, "Knight of New Benalia", Zone::Battlefield);
    let enemy = spawn(&mut game, opponent, Card::HillGiant, Zone::Battlefield);
    game.state.objects[crew as usize].summoning_sick = true;
    let artifact = put(&mut game, P, "Candy Trail", Zone::Library);
    let legend = put(&mut game, P, "Boseiju, Who Endures", Zone::Library);
    let saga = put(&mut game, P, "History of Benalia", Zone::Library);
    let basic = spawn(&mut game, P, Card::Island, Zone::Library);
    let opt = put(&mut game, P, "Opt", Zone::Library);
    assert!(!game.is_creature(ship));
    start_activation(&mut game, ship, 0);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    reject(&mut game, Action::FinishCrew);
    let opposing_crewer = Action::ChooseCrewer {
        object: game.object_ref(enemy),
    };
    reject(&mut game, opposing_crewer);
    let exact_crewer = Action::ChooseCrewer {
        object: game.object_ref(crew),
    };
    act(&mut game, exact_crewer);
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(crew).tapped);
    assert!(game.is_creature(ship));
    assert_eq!(stats(&game, ship), (4, 5));
    assert!(game.keywords(ship).contains(Keywords::FLYING));

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: ship });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..24 {
        if matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    assert_eq!(game.state.players[opponent.index()].life, 16);
    let choice = game.observe(P).library_selection.unwrap();
    assert_eq!(choice.candidates.len(), 3);
    assert!(game.observe(opponent).library_selection.is_none());
    for card in [artifact, legend, saga] {
        assert!(choice.candidates.contains(&game.object_ref(card)));
    }
    for card in [basic, opt] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: legend });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(legend).zone, Zone::Hand);
    for card in [artifact, saga, basic, opt] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
}

#[test]
fn triumph_greatest_power_uses_one_legendary_count_for_a_wide_honor_guard_cohort() {
    for count in [8, 72] {
        let mut game = scenario(P);
        let saga = put(&mut game, P, "Triumph of Gerrard", Zone::Hand);
        put(&mut game, P, "Danitha Capashen, Paragon", Zone::Battlefield);
        put(&mut game, P, "Baird, Steward of Argive", Zone::Battlefield);
        let opposing = put(
            &mut game,
            P.other(),
            "Kwende, Pride of Femeref",
            Zone::Battlefield,
        );
        for _ in 0..64 {
            put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
        }
        let guards: Vec<_> = (0..count)
            .map(|_| put(&mut game, P, "Benalish Honor Guard", Zone::Battlefield))
            .collect();
        cast(&mut game, saga, None);
        advance_to_choice(&mut game, |pending| {
            matches!(pending, Pending::Targets { .. })
        });
        assert_eq!(stats(&game, guards[0]), (4, 2));
        assert_eq!(stats(&game, opposing), (2, 2));
        Game::take_layered_stat_work();
        target_card(&mut game, guards[count - 1]);
        let (provider_visits, legend_walks) = Game::take_layered_stat_work();
        assert!(
            provider_visits <= 20 * count + 128,
            "{count} guards required {provider_visits} visited scaling provider rows"
        );
        assert!(
            legend_walks <= 6,
            "{count} guards required {legend_walks} whole-world legendary counts"
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(guards[count - 1], CounterKind::PlusOne),
            1
        );
        assert_eq!(game.counter_count(guards[0], CounterKind::PlusOne), 0);
    }
}
#[test]
fn triumph_and_honor_guard_share_one_inventory_of_aura_granted_legendaries() {
    const WIDTH: usize = 36;
    let mut game = scenario(P);
    put(&mut game, P, "Mirror Box", Zone::Battlefield);
    for name in ["Grizzly Bears", "Knight of New Benalia"] {
        for _ in 0..WIDTH / 2 {
            let creature = put(&mut game, P, name, Zone::Battlefield);
            let aura = put(&mut game, P, "On Serra's Wings", Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(game.object_ref(creature));
        }
    }
    let guard = put(&mut game, P, "Benalish Honor Guard", Zone::Battlefield);
    let saga = put(&mut game, P, "Triumph of Gerrard", Zone::Hand);
    assert_eq!(stats(&game, guard), (WIDTH as i128 + 2, 2));
    cast(&mut game, saga, None);
    advance_to_choice(&mut game, |pending| {
        matches!(pending, Pending::Targets { .. })
    });
    Game::take_legendary_grant_rows();
    let offered = game.legal_actions();
    let read = Game::take_legendary_grant_rows();
    assert!(
        read <= WIDTH * 4,
        "{WIDTH} aura grants required {read} provider rows"
    );
    assert_eq!(
        offered
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseTarget { .. }))
            .collect::<Vec<_>>(),
        vec![Action::ChooseTarget {
            target: Target::Card(guard)
        }],
    );
    target_card(&mut game, guard);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(guard, CounterKind::PlusOne), 1);
}
