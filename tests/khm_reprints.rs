use rustmage as _;

mod support;

use rustmage_core::{cards::*, engine::*};
use support::*;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn activation(id: CardId) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn select(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn reach(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..72 {
        if done(g) || g.outcome().is_some() {
            return;
        }
        if let Some(range) = g.damage_assignment_range() {
            act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::Pass | Action::PutTrigger { .. } | Action::FinishBlockers
                )
            });
        }
    }
    panic!("expected combat or a decision while {:?}", g.state.pending);
}

fn tokens(g: &Game, p: Player, definition: u16) -> Vec<CardId> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| {
            o.controller == p
                && o.zone == Zone::Battlefield
                && o.is_token()
                && o.card == Card::from_catalogue_id(definition)
        })
        .map(|o| o.id)
        .collect()
}

fn declare(g: &mut Game, list: &[CardId]) {
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    for &card in list {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn annul_tests_the_chosen_face_of_the_spell_and_the_artifact_or_enchantment_union() {
    let p = Player::P0;
    for (name, back, permitted) in [
        ("Halvar, God of Battle // Sword of the Realms", true, true),
        ("Halvar, God of Battle // Sword of the Realms", false, false),
        ("Goldvein Pick", false, true),
        ("Phyrexian Arena", false, true),
        ("Grizzly Bears", false, false),
    ] {
        let mut g = scenario(p);
        let candidate = put(&mut g, p, name, Zone::Hand);
        if back {
            act(&mut g, Action::AnnounceBack { card: candidate });
            pay(&mut g);
        } else {
            cast(&mut g, candidate, None);
        }
        act(&mut g, Action::Pass);
        let counter = put(&mut g, p.other(), "Annul", Zone::Hand);
        let offer = Action::AnnounceCast { card: counter };
        assert_eq!(g.legal_actions().contains(&offer), permitted);
        if permitted {
            act(&mut g, offer);
            select(&mut g, Target::Spell(candidate));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(candidate).zone, Zone::Graveyard);
        } else {
            reject(&mut g, offer);
        }
    }
}

#[test]
fn disdainful_stroke_counts_the_announced_x_and_the_full_value_of_a_discounted_foretold_cast() {
    let p = Player::P0;
    for x in [1, 2] {
        let mut g = scenario(p);
        let candidate = put(&mut g, p, "Marketback Walker", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: candidate });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        act(&mut g, Action::Pass);
        let counter = put(&mut g, p.other(), "Disdainful Stroke", Zone::Hand);
        assert_eq!(
            g.legal_actions()
                .contains(&Action::AnnounceCast { card: counter }),
            x == 2
        );
        if x == 2 {
            cast(&mut g, counter, Some(Target::Spell(candidate)));
            settle(&mut g);
            assert_eq!(g.object_view(candidate).zone, Zone::Graveyard);
        }
    }
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Sarulf's Packmate", Zone::Hand);
    let object = g.object_ref(creature);
    act(&mut g, Action::AnnounceForetell { object });
    choose(&mut g, |a| matches!(a, Action::PayForetell { .. }));
    for expected in [p.other(), p] {
        g.begin_step(Step::End);
        g.give_priority();
        pair(&mut g);
        assert_eq!(g.state.active, expected);
    }
    g.begin_step(Step::Main1);
    g.give_priority();
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    let object = g.object_ref(creature);
    act(
        &mut g,
        Action::AnnounceForetold {
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
    act(&mut g, Action::Pass);
    g.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 1];
    let counter = put(&mut g, p.other(), "Disdainful Stroke", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn cavalry_haste_allows_a_fresh_attack_and_its_tap_cost_can_be_paid_only_once() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cavalry = put(&mut g, p, "Axgard Cavalry", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let fresh = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, fresh, None);
    settle(&mut g);
    let mut before = g.clone();
    before.begin_step(Step::Attackers);
    before.state.pending = Pending::Attackers;
    reject(&mut before, Action::Attack { card: fresh });
    act(&mut g, activation(cavalry));
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(rival)
    }));
    select(&mut g, Target::Card(fresh));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(cavalry).tapped && g.keywords(fresh).contains(Keywords::HASTE));
    reject(&mut g, activation(cavalry));
    declare(&mut g, &[fresh]);
    assert!(g.observe(p).attackers.contains(&fresh));
    g.finish_cleanup();
    assert!(!g.keywords(fresh).contains(Keywords::HASTE));
}

#[test]
fn seize_discards_before_any_response_then_draws_two_and_mints_one_spendable_treasure() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Seize the Spoils", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let card = put(&mut g, p, "Forest", Zone::Hand);
    let top = put(&mut g, p, "Swamp", Zone::Library);
    let top2 = put(&mut g, p, "Island", Zone::Library);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(card);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert!(tokens(&g, p, 5302).is_empty());
    let mut stopped = g.clone();
    act(&mut stopped, Action::Pass);
    let counter = put(&mut stopped, p.other(), "Cancel", Zone::Hand);
    cast(&mut stopped, counter, Some(Target::Spell(spell)));
    settle(&mut stopped);
    assert_eq!(stopped.object_view(top2).zone, Zone::Library);
    assert_eq!(stopped.object_view(card).zone, Zone::Graveyard);
    assert!(tokens(&stopped, p, 5302).is_empty());
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
    assert_eq!(g.object_view(top2).zone, Zone::Hand);
    let treasure = tokens(&g, p, 5302);
    assert_eq!(treasure.len(), 1);
    for color in 0..5 {
        let mut spent = g.clone();
        spent.state.players[p.index()].mana = [0; 6];
        let mut unit = [0; 6];
        unit[color] = 1;
        choose(
            &mut spent,
            |a| matches!(a,Action::ActivateMana{card,production,..} if *card==treasure[0] && *production==unit),
        );
        assert_eq!(spent.state.players[p.index()].mana, unit);
        assert!(tokens(&spent, p, 5302).is_empty());
    }
}

#[test]
fn broken_wings_rechecks_its_three_target_qualities_after_abilities_change() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ground = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let flier = put(&mut g, p.other(), "Healer's Hawk", Zone::Battlefield);
    let artifact = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Phyrexian Arena", Zone::Battlefield);
    let spell = put(&mut g, p, "Broken Wings", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    for id in [flier, artifact, enchantment] {
        let mut branch = g.clone();
        select(&mut branch, Target::Card(id));
        pay(&mut branch);
        if id == flier {
            let mut saved = branch.clone();
            act(&mut saved, Action::Pass);
            let aura = put(&mut saved, p.other(), "Eaten by Piranhas", Zone::Hand);
            cast(&mut saved, aura, Some(Target::Card(flier)));
            settle(&mut saved);
            assert!(
                saved.on_battlefield(flier) && !saved.keywords(flier).contains(Keywords::FLYING)
            );
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn fynn_counts_every_connected_deathtouch_creature_and_ten_poison_ends_the_game() {
    let p = Player::P1;
    let mut g = scenario(p);
    let fynn = put(&mut g, p, "Fynn, the Fangbearer", Zone::Battlefield);
    let vampire = put(&mut g, p, "Vampire Nighthawk", Zone::Battlefield);
    let ground = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(g.keywords(fynn).contains(Keywords::DEATHTOUCH));
    declare(&mut g, &[fynn, vampire, ground]);
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::FinishBlockers)
    });
    for (blocked, start, expected) in [(false, 0, 4), (true, 0, 2), (false, 6, 10)] {
        let mut branch = g.clone();
        branch.state.players[p.other().index()].poison_counters = start;
        if blocked {
            act(
                &mut branch,
                Action::Block {
                    blocker,
                    attacker: fynn,
                },
            );
        }
        act(&mut branch, Action::FinishBlockers);
        reach(&mut branch, |g| {
            g.state.players[p.other().index()].poison_counters == expected
        });
        assert_eq!(
            branch.state.players[p.other().index()].poison_counters,
            expected
        );
        assert_eq!(
            branch.outcome(),
            (expected == 10).then_some(Outcome::Winner(p))
        );
    }
}

#[test]
fn snakeskin_veil_invalidates_enemy_removal_and_leaves_the_counter_at_cleanup() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let removal = put(&mut g, p.other(), "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(bear)));
    act(&mut g, Action::Pass);
    let veil = put(&mut g, p, "Snakeskin Veil", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: veil });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    select(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(bear) && g.keywords(bear).contains(Keywords::HEXPROOF));
    assert_eq!(stats(&g, bear), (3, 3));
    assert_eq!(g.object_view(removal).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert!(!g.keywords(bear).contains(Keywords::HEXPROOF));
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
}

#[test]
fn immersturm_predators_first_tap_triggers_and_a_second_sacrifice_does_not_tap_it_again() {
    let p = Player::P0;
    let mut g = scenario(p);
    let predator = put(&mut g, p, "Immersturm Predator", Zone::Battlefield);
    let grave = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let first = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let sacrifice = |g: &mut Game, id| {
        act(g, activation(predator));
        let object = g.object_ref(predator);
        reject(g, Action::ChooseAdditionalCost { object });
        let object = g.object_ref(id);
        act(g, Action::ChooseAdditionalCost { object });
        pay(g);
    };
    sacrifice(&mut g, first);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    pair(&mut g);
    assert!(
        g.object_view(predator).tapped && g.keywords(predator).contains(Keywords::INDESTRUCTIBLE)
    );
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(none.counter_count(predator, CounterKind::PlusOne), 1);
    select(&mut g, Target::Card(grave));
    let mut stale = g.clone();
    stale.move_object(grave, Zone::Hand);
    stale.move_object(grave, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.counter_count(predator, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.object_view(grave).zone, Zone::Exile);
    assert_eq!(stats(&g, predator), (4, 4));
    sacrifice(&mut g, second);
    settle(&mut g);
    assert_eq!(g.counter_count(predator, CounterKind::PlusOne), 1);
    g.finish_cleanup();
    assert!(g.keywords(predator).contains(Keywords::FLYING));
    assert!(!g.keywords(predator).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn goldvein_pick_equips_at_its_printed_cost_and_pays_its_controller_for_the_bearers_combat_damage()
{
    let p = Player::P0;
    let mut g = scenario(p);
    let pick = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activation(pick));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    select(&mut g, Target::Card(elf));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, elf), (2, 2));
    for attacker in [p, p.other()] {
        let mut branch = g.clone();
        if attacker != p {
            let object = branch.object_ref(elf);
            branch.change_controller(object, attacker);
            branch.state.active = attacker;
            branch.give_priority();
            branch.state.objects[elf as usize].summoning_sick = false;
        }
        declare(&mut branch, &[elf]);
        reach(&mut branch, |g| !tokens(g, p, 5302).is_empty());
        assert_eq!(tokens(&branch, p, 5302).len(), 1);
        assert!(tokens(&branch, p.other(), 5302).is_empty());
        assert_eq!(branch.state.players[attacker.other().index()].life, 18);
    }
}

#[test]
fn youthful_valkyrie_marks_each_other_friendly_angel_only() {
    let p = Player::P1;
    let mut g = scenario(p);
    let watcher = put(&mut g, p, "Youthful Valkyrie", Zone::Hand);
    cast(&mut g, watcher, None);
    settle(&mut g);
    assert!(g.keywords(watcher).contains(Keywords::FLYING));
    assert_eq!(stats(&g, watcher), (1, 3));
    for (owner, name, expected) in [
        (p.other(), "Serra Angel", 0),
        (p, "Grizzly Bears", 0),
        (p, "Serra Angel", 1),
        (p, "Youthful Valkyrie", 2),
    ] {
        let card = put(&mut g, owner, name, Zone::Hand);
        if owner == p {
            cast(&mut g, card, None);
        } else {
            g.move_object(card, Zone::Battlefield);
            g.prepare_triggers();
        }
        settle(&mut g);
        assert_eq!(g.counter_count(watcher, CounterKind::PlusOne), expected);
        assert_eq!(
            stats(&g, watcher),
            (1 + i128::from(expected), 3 + i128::from(expected))
        );
    }
}

#[test]
fn all_five_normal_basics_enter_untapped_and_produce_only_their_ordinary_color() {
    let p = Player::P0;
    for (index, name) in ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .into_iter()
        .enumerate()
    {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        act(&mut g, Action::PlayLand { card });
        assert!(!g.object_view(card).tapped && !g.object_view(card).snow);
        assert!(g.has_subtype(card, name));
        g.state.players[p.index()].mana = [0; 6];
        act(&mut g, Action::TapMana { card });
        let mut color = [0; 6];
        color[index] = 1;
        assert_eq!(g.state.players[p.index()].mana, color);
        assert!(g.observe(p).mana_lots.iter().all(|lot| !lot.snow_source));
        let land = g.object_view(card).card;
        assert!(
            Game::new(Config {
                decks: [vec![land; 60], vec![Card::Forest; 60]],
                seed: 3394,
                starting_player: p,
                deck_rules: DeckRules::Constructed
            })
            .is_ok()
        );
    }
}
