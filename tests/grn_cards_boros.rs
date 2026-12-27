//! Guilds of Ravnica white, red, and Boros card scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SOLDIER: Card = Card::from_catalogue_id(6078);
const ANGEL: Card = Card::from_catalogue_id(5569);
const GOBLIN: Card = Card::from_catalogue_id(5324);

fn player_life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn select(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn pass_to(game: &mut Game, pending: Pending) {
    for _ in 0..20 {
        if game.state.pending == pending {
            return;
        }
        assert_eq!(game.state.pending, Pending::Priority);
        act(game, Action::Pass);
    }
    panic!("did not reach {pending:?}");
}

fn attack(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_to(game, Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

fn tokens(game: &Game, card: Card) -> Vec<ObjectView> {
    game.observe(P)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.card == card)
        .collect()
}

fn play(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let spell = put(game, player, name, Zone::Hand);
    cast(game, spell, target);
    settle(game);
    spell
}

#[test]
fn mentor_uses_the_actual_declared_attacker_and_live_power() {
    for (name, printed_keywords) in [
        ("Blade Instructor", Keywords::NONE),
        (
            "Parhelion Patrol",
            Keywords::FLYING.union(Keywords::VIGILANCE),
        ),
        ("Sunhome Stalwart", Keywords::FIRST_STRIKE),
    ] {
        let mut game = scenario(P);
        let mentor = put(&mut game, P, name, Zone::Battlefield);
        let recruit = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let equal = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let idle = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[equal as usize].growth.power =
            game.object_view(mentor).power - game.object_view(equal).power;
        assert!(game.keywords(mentor).contains(printed_keywords), "{name}");
        attack(&mut game, &[mentor, recruit, equal]);
        assert!(!game.object_view(mentor).tapped || name != "Parhelion Patrol");
        reject(&mut game, select(equal));
        reject(&mut game, select(idle));
        act(&mut game, select(recruit));
        settle(&mut game);
        assert_eq!(
            game.counter_count(recruit, CounterKind::PlusOne),
            1,
            "{name}"
        );
    }
}

#[test]
fn bounty_agent_pays_its_exact_cost_to_destroy_a_legendary_artifact_creature_or_enchantment() {
    let mut game = scenario(P);
    let agent = put(&mut game, P, "Bounty Agent", Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let legendary = put(&mut game, Q, "The Celestus", Zone::Battlefield);
    let land = put(&mut game, Q, "Boseiju, Who Endures", Zone::Battlefield);
    assert!(game.keywords(agent).contains(Keywords::VIGILANCE));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: agent,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut game, select(ordinary));
    reject(&mut game, select(land));
    act(&mut game, select(legendary));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(agent).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(legendary).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ordinary).zone, Zone::Battlefield);
}

#[test]
fn white_auras_apply_their_separate_attached_rules() {
    let mut game = scenario(P);
    let elk = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let vigil = play(&mut game, P, "Candlelight Vigil", Some(Target::Card(elk)));
    assert_eq!(stats(&game, elk), (4, 3));
    assert!(game.keywords(elk).contains(Keywords::VIGILANCE));
    game.move_object(vigil, Zone::Graveyard);
    assert_eq!(stats(&game, elk), (1, 1));
    assert!(!game.keywords(elk).contains(Keywords::VIGILANCE));

    let enemy = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    let demotion = play(&mut game, P, "Demotion", Some(Target::Card(enemy)));
    assert!(!game.can_block_pair(enemy, elk));
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ActivateMana { card, .. } if *card == enemy))
    );
    game.move_object(demotion, Zone::Graveyard);
    assert!(game.can_block_pair(enemy, elk));

    play(&mut game, P, "Luminous Bonds", Some(Target::Card(elk)));
    assert!(!game.can_declare_attacker(P, elk));
    assert!(
        game.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ActivateMana { card, .. } if *card == elk))
    );

    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    play(&mut game, P, "Maniacal Rage", Some(Target::Card(blocker)));
    assert_eq!(stats(&game, blocker), (4, 4));
    assert!(!game.can_block_pair(blocker, attacker));
}

#[test]
fn white_targeted_spells_recheck_toughness_and_limit_counter_choices() {
    let mut game = scenario(P);
    let tall = put(&mut game, Q, "Wall of Runes", Zone::Battlefield);
    let small = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let collar = put(&mut game, P, "Collar the Culprit", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: collar });
    reject(&mut game, select(small));
    act(&mut game, select(tall));
    pay(&mut game);
    let mut weaker = game.clone();
    weaker.add_counter(tall, CounterKind::MinusOne, 1);
    settle(&mut weaker);
    assert_eq!(weaker.object_view(tall).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(tall).zone, Zone::Graveyard);

    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let gird = put(&mut game, P, "Gird for Battle", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: gird });
    act(&mut game, select(small));
    reject(&mut game, select(small));
    act(&mut game, select(ally));
    pay(&mut game);
    game.move_object(small, Zone::Exile);
    game.move_object(small, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(small, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
}

#[test]
fn white_convoke_uses_creature_payments_and_exact_entry_receipts() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    for name in [
        "Conclave Tribunal",
        "Flight of Equenauts",
        "Ledev Guardian",
        "Loxodon Restorer",
        "Venerated Loxodon",
    ] {
        let mut game = scenario(P);
        let white = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
        let green = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let intended = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, P, name, Zone::Hand);
        let life = player_life(&game, P);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::BeginConvoke);
        for (card, contribution) in [
            (white, ConvokeContribution::White),
            (green, ConvokeContribution::Generic),
        ] {
            let object = game.object_ref(card);
            act(
                &mut game,
                Action::ChooseConvoker {
                    object,
                    contribution,
                },
            );
        }
        pay(&mut game);
        assert!(
            game.object_view(white).tapped && game.object_view(green).tapped,
            "{name}"
        );
        if name == "Venerated Loxodon" {
            game.move_object(green, Zone::Exile);
            game.move_object(green, Zone::Battlefield);
        }
        if name == "Conclave Tribunal" {
            pass_pair(&mut game);
            act(&mut game, select(intended));
        }
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield, "{name}");
        match name {
            "Conclave Tribunal" => {
                assert_eq!(game.object_view(intended).zone, Zone::Exile);
                game.move_object(spell, Zone::Graveyard);
                assert_eq!(game.object_view(intended).zone, Zone::Battlefield);
            }
            "Flight of Equenauts" => assert!(game.keywords(spell).contains(Keywords::FLYING)),
            "Ledev Guardian" => assert_eq!(stats(&game, spell), (2, 4)),
            "Loxodon Restorer" => assert_eq!(player_life(&game, P) - life, 4),
            "Venerated Loxodon" => {
                assert_eq!(game.counter_count(white, CounterKind::PlusOne), 1);
                assert_eq!(game.counter_count(green, CounterKind::PlusOne), 0);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn crush_contraband_resolves_the_remaining_chosen_mode() {
    let mut game = scenario(P);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Glorious Anthem", Zone::Battlefield);
    let spell = put(&mut game, P, "Crush Contraband", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(&mut game, select(artifact));
    act(&mut game, select(enchantment));
    pay(&mut game);
    game.move_object(artifact, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enchantment).zone, Zone::Exile);
}

#[test]
fn dawn_of_hope_links_actual_life_gain_and_its_paid_draw() {
    let mut game = scenario(P);
    let dawn = put(&mut game, P, "Dawn of Hope", Zone::Battlefield);
    activate(&mut game, dawn, 0, None);
    settle(&mut game);
    let [soldier]: [ObjectView; 1] = tokens(&game, SOLDIER).try_into().unwrap();
    assert!(soldier.keywords.contains(Keywords::LIFELINK));
    let hand = game.hand_count(P);
    let life = player_life(&game, P);
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(soldier.id),
        target: Target::Player(Q),
        amount: 1,
        combat: true,
        preventable: true,
    }]);
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.hand_count(P), hand);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(game.hand_count(P), hand + 1);
    assert_eq!(player_life(&game, P), life + 1);
}

#[test]
fn white_token_spells_and_death_replace_only_the_created_creatures() {
    let mut game = scenario(P);
    let witness = put(&mut game, P, "Hunted Witness", Zone::Battlefield);
    play(&mut game, P, "Shock", Some(Target::Card(witness)));
    assert_eq!(tokens(&game, SOLDIER).len(), 1);
    play(&mut game, P, "Divine Visitation", None);
    play(&mut game, P, "Sworn Companions", None);
    assert_eq!(tokens(&game, SOLDIER).len(), 1);
    let angels = tokens(&game, ANGEL);
    assert_eq!(angels.len(), 2);
    for angel in angels {
        assert_eq!((angel.power, angel.toughness), (4, 4));
        assert!(
            angel
                .keywords
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
    }

    let legion = put(&mut game, P, "Light of the Legion", Zone::Battlefield);
    let white = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
    let green = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    play(&mut game, P, "Murder", Some(Target::Card(legion)));
    assert_eq!(game.counter_count(white, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(green, CounterKind::PlusOne), 0);
}

#[test]
fn white_entry_triggers_apply_exact_taps_and_stat_boosts() {
    let mut game = scenario(P);
    let first = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let packbeast = put(&mut game, P, "Intrusive Packbeast", Zone::Hand);
    cast(&mut game, packbeast, None);
    pass_pair(&mut game);
    reject(&mut game, select(ally));
    act(&mut game, select(first));
    act(&mut game, select(second));
    settle(&mut game);
    assert!(game.object_view(first).tapped && game.object_view(second).tapped);
    assert!(game.keywords(packbeast).contains(Keywords::VIGILANCE));

    let guard = put(&mut game, P, "Tenth District Guard", Zone::Hand);
    cast(&mut game, guard, None);
    pass_pair(&mut game);
    act(&mut game, select(first));
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 3));
    assert_eq!(stats(&game, second), (2, 2));
}

#[test]
fn white_combat_triggers_keep_their_cohorts_and_subjects() {
    for name in [
        "Haazda Marshal",
        "Inspiring Unicorn",
        "Roc Charger",
        "Skyline Scout",
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let third = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let idle = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        attack(&mut game, &[source, ally, third]);
        game.state.players[P.index()].mana = [8; 6];
        if name == "Roc Charger" {
            reject(&mut game, select(source));
            act(&mut game, select(ally));
        }
        if name == "Skyline Scout" {
            pass_pair(&mut game);
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        }
        settle(&mut game);
        match name {
            "Haazda Marshal" => assert_eq!(tokens(&game, SOLDIER).len(), 1),
            "Inspiring Unicorn" => assert_eq!(stats(&game, idle), (3, 3)),
            "Roc Charger" => assert!(game.keywords(ally).contains(Keywords::FLYING)),
            "Skyline Scout" => assert!(game.keywords(source).contains(Keywords::FLYING)),
            _ => unreachable!(),
        }

        if name == "Haazda Marshal" {
            let life = player_life(&game, P);
            play(&mut game, P, "Take Heart", Some(Target::Card(third)));
            assert_eq!(stats(&game, third), (3, 3));
            assert_eq!(player_life(&game, P) - life, 3);
            let blow = put(&mut game, P, "Righteous Blow", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: blow });
            reject(&mut game, select(idle));
            act(&mut game, select(ally));
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
        }
    }
}
