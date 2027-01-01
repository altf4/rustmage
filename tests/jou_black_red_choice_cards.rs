use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, target);
    card
}

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishBlockers | Action::FinishAttackers
            )
        });
    }
    panic!("expected the next step within one turn");
}

fn branch(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let actor = g.actor().unwrap();
    let mut child = g.clone();
    child.apply_index(actor, g.revision(), index).unwrap();
    act(g, action.clone());
    assert_eq!(child.snapshot(), g.snapshot());
    child.restore(&saved).unwrap();
    assert_eq!(child.snapshot(), saved);
    act(&mut child, action);
    assert_eq!(child.snapshot(), g.snapshot());
    for seat in [P, Q] {
        assert_eq!(child.observe(seat).known_hand, g.observe(seat).known_hand);
    }
}

fn aim(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

#[test]
fn maggot_reveals_even_if_it_left_and_returns_the_chosen_nonland_immediately() {
    let mut g = scenario(P);
    let [land, creature, spell] =
        ["Island", "Bear Cub", "Shock"].map(|n| put(&mut g, Q, n, Zone::Hand));
    let maggot = play(&mut g, "Brain Maggot", None);
    passes(&mut g);
    assert_eq!(stats(&g, maggot), (1, 1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    aim(&mut g, Target::Player(Q));
    assert!(g.observe(P).known_hand.is_empty());
    let mut gone = g.clone();
    gone.move_object(maggot, Zone::Graveyard);
    settle(&mut gone);
    for id in [land, creature, spell] {
        assert_eq!(gone.object_view(id).zone, Zone::Hand);
        assert!(gone.observe(P).known_hand.contains(&gone.object_ref(id)));
    }
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    for id in [land, creature, spell] {
        assert!(g.observe(P).known_hand.contains(&g.object_ref(id)));
    }
    let select = |object| Action::ChooseHandCard {
        object: Some(object),
    };
    let invalid = select(g.object_ref(land));
    reject(&mut g, invalid);
    reject(&mut g, Action::ChooseHandCard { object: None });
    for chosen in [creature, spell] {
        let mut child = g.clone();
        branch(&mut child, select(g.object_ref(chosen)));
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Zone::Exile);
        assert_eq!(child.object_view(land).zone, Zone::Hand);
        child.move_object(maggot, Zone::Hand);
        assert!(child.state.stack.is_empty());
        for id in [land, creature, spell] {
            assert_eq!(child.object_view(id).zone, Zone::Hand);
        }
        assert_ne!(child.object_ref(chosen), g.object_ref(chosen));
    }
}

#[test]
fn macar_targets_on_untap_then_can_exile_a_creature_for_gold_even_if_macar_leaves() {
    let mut g = scenario(P);
    let king = play(&mut g, "King Macar, the Gold-Cursed", None);
    settle(&mut g);
    assert_eq!(stats(&g, king), (2, 3));
    g.tap_objects_as(P, &[king]);
    let victim = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    play(&mut g, "Cerulean Wisps", Some(Target::Card(king)));
    passes(&mut g);
    assert!(!g.object_view(king).tapped);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    let mut himself = g.clone();
    aim(&mut himself, Target::Card(king));
    passes(&mut himself);
    act(&mut himself, Action::ChooseOptional { accept: true });
    settle(&mut himself);
    assert_eq!(himself.object_view(king).zone, Zone::Exile);
    assert_eq!(himself.controlled_token_ids(P).count(), 1);
    aim(&mut g, Target::Card(victim));
    let mut invalid = g.clone();
    invalid.move_object(victim, Zone::Hand);
    settle(&mut invalid);
    assert_eq!(invalid.controlled_token_ids(P).count(), 0);
    g.move_object(king, Zone::Graveyard);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(decline.on_battlefield(victim));
    assert_eq!(decline.controlled_token_ids(P).count(), 0);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    assert_eq!(g.controlled_token_ids(Q).count(), 0);
    let gold = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    assert!(g.has_subtype(gold, "Gold"));
    let token = g.object_view(gold);
    assert_eq!((token.kinds, token.colors), (ARTIFACT_KIND, 0));
    g.tap_objects_as(P, &[gold]);
    g.state.players[P.index()].mana = [0; 6];
    for color in 0..6 {
        let mut child = g.clone();
        let mut production = [0; 6];
        production[color] = 1;
        let action = Action::ActivateMana {
            card: gold,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production,
        };
        if color == 5 {
            reject(&mut child, action);
        } else {
            act(&mut child, action);
            assert_eq!(child.state.players[P.index()].mana, production);
            assert_eq!(child.controlled_token_ids(P).count(), 0);
        }
    }
}

#[test]
fn macar_can_exile_a_token_during_upkeep_from_the_normal_untap_step() {
    let mut g = scenario(Q);
    let king = put(&mut g, P, "King Macar, the Gold-Cursed", Zone::Battlefield);
    g.tap_objects_as(P, &[king]);
    let spell = put(&mut g, Q, "Flurry of Horns", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let minotaur = g.controlled_token_ids(Q).next().unwrap();
    g.state.step = Step::End;
    g.give_priority();
    passes(&mut g);
    assert_eq!(g.state.step, Step::Upkeep);
    assert!(!g.object_view(king).tapped);
    aim(&mut g, Target::Card(minotaur));
    passes(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(Q).count(), 1);
    let gold = g.controlled_token_ids(P).next().unwrap();
    assert!(g.has_subtype(gold, "Gold"));
}

#[test]
fn knowledge_and_power_targets_once_per_scry_then_offers_one_payment_at_resolution() {
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, P, "Knowledge and Power", Zone::Battlefield);
    put(&mut g, Q, "Knowledge and Power", Zone::Battlefield);
    play(&mut g, "Preordain", None);
    passes(&mut g);
    for _ in 0..2 {
        assert!(g.observe(Q).known_library_top[P.index()].is_none());
        choose(&mut g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
    assert_eq!(g.actor(), Some(P));
    let mut player = g.clone();
    aim(&mut player, Target::Player(Q));
    player.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    passes(&mut player);
    let payment = Action::PayResolutionMana {
        payment: [0, 0, 0, 0, 0, 2],
    };
    branch(&mut player, payment.clone());
    settle(&mut player);
    assert_eq!(player.state.players[Q.index()].life, 18);
    assert_eq!(player.state.players[P.index()].mana, [0; 6]);

    aim(&mut g, Target::Card(enemy));
    assert_eq!(g.state.stack.len(), 1);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut gone = g.clone();
    gone.move_object(enemy, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.state.players[P.index()].mana, [0, 0, 0, 0, 0, 2]);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(enemy).damage, 0);
    assert_eq!(decline.state.players[P.index()].mana, [0, 0, 0, 0, 0, 2]);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    act(&mut g, payment);
    settle(&mut g);
    assert_eq!(g.object_view(enemy).damage, 2);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn flamespeaker_exiles_one_for_each_hit_and_allows_only_normal_paid_plays_this_turn() {
    let mut g = scenario(P);
    let speaker = put(&mut g, P, "Prophetic Flamespeaker", Zone::Battlefield);
    let below = put(&mut g, P, "Forest", Zone::Library);
    let spell = put(&mut g, P, "Shock", Zone::Library);
    let land = put(&mut g, P, "Mountain", Zone::Library);
    assert_eq!(stats(&g, speaker), (1, 3));
    assert!(
        g.keywords(speaker)
            .contains(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE))
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: speaker });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.object_view(land).zone == Zone::Exile);
    assert_eq!(g.state.players[Q.index()].life, 19);
    assert_eq!(g.object_view(spell).zone, Zone::Library);
    let play_land = Action::PlayLand { card: land };
    reject(&mut g, play_land.clone());
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.object_view(below).zone, Zone::Library);
    for seat in [P, Q] {
        for id in [land, spell] {
            assert!(
                g.observe(seat)
                    .objects
                    .iter()
                    .any(|o| o.id == id && o.zone == Zone::Exile)
            );
        }
    }
    let announce = Action::AnnounceExile { card: spell };
    let mut expired = g.clone();
    expired.finish_cleanup();
    expired.finish_cleanup();
    expired.begin_step(Step::Main1);
    expired.give_priority();
    expired.state.players[P.index()].mana = [8; 6];
    reject(&mut expired, play_land.clone());
    reject(&mut expired, announce.clone());
    let mut spent = g.clone();
    let forest = put(&mut spent, P, "Forest", Zone::Hand);
    act(&mut spent, Action::PlayLand { card: forest });
    reject(&mut spent, play_land.clone());
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, announce.clone());
    branch(&mut g, play_land);
    act(&mut g, Action::TapMana { card: land });
    act(&mut g, announce);
    aim(&mut g, Target::Player(Q));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.players[Q.index()].life, 16);
}

#[test]
fn worst_fears_shares_hidden_information_and_decisions_for_one_turn_using_the_victims_resources() {
    let mut g = scenario(P);
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
            seed: 87,
            starting_player: P,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools: [vec![Card::Shock], vec![Card::HillGiant]],
        },
    )
    .unwrap();
    g.state.outside_game = configured.state.outside_game;
    let hidden = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let spare = put(&mut g, Q, "Island", Zone::Hand);
    let fears = play(&mut g, "Worst Fears", Some(Target::Player(Q)));
    let mut invalid = g.clone();
    put(&mut invalid, Q, "Leyline of Sanctity", Zone::Battlefield);
    settle(&mut invalid);
    assert_eq!(invalid.object_view(fears).zone, Zone::Graveyard);
    assert!(invalid.observe(P).player_control.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(fears).zone, Zone::Exile);
    let pending = g.observe(P).player_control.unwrap();
    assert_eq!(pending.pending[Q.index()], Some(P));
    assert_eq!(pending.pending_follow_up_turns, [0; 2]);
    assert!(!g.observe(P).objects.iter().any(|o| o.id == hidden));
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(g.actor(), Some(P));
    assert_eq!(g.semantic_actor(), Some(Q));
    let view = g.observe(P);
    assert!(view.objects.iter().any(|o| o.id == hidden));
    assert_eq!(view.owned_outside, Some([Some(vec![Card::Shock]), None]));
    assert_eq!(
        g.observe(Q).owned_outside,
        Some([None, Some(vec![Card::HillGiant])])
    );
    g.state.players[P.index()].mana = [8; 6];
    g.state.players[Q.index()].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: hidden });
    g.state.players[Q.index()].mana = [0, 0, 0, 0, 1, 1];
    branch(&mut g, Action::AnnounceCast { card: hidden });
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [8; 6]);
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(hidden).controller, Q);
    advance(&mut g, |g| g.state.active == P);
    assert!(g.observe(P).player_control.is_none());
    let fresh = put(&mut g, Q, "Hill Giant", Zone::Hand);
    assert_eq!(g.object_view(spare).zone, Zone::Hand);
    assert!(!g.observe(P).objects.iter().any(|o| o.id == fresh));
}

#[test]
fn worst_fears_can_target_its_caster_to_overwrite_earlier_control_of_that_turn() {
    let mut g = scenario(P);
    g.schedule_player_control(P, Q, false);
    let card = play(&mut g, "Worst Fears", Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(
        g.observe(P).player_control.unwrap().pending[P.index()],
        Some(P)
    );
    g.finish_cleanup();
    assert_eq!(g.state.active, Q);
    g.finish_cleanup();
    assert_eq!(g.state.active, P);
    assert_eq!(g.actor(), Some(P));
    assert_eq!(g.semantic_actor(), Some(P));
}
