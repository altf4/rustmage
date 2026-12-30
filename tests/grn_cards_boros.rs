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
    declare_attackers(game, attackers);
}

fn declare_attackers(game: &mut Game, attackers: &[CardId]) {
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
        ("Aurelia, Exemplar of Justice", Keywords::FLYING),
        ("Boros Challenger", Keywords::NONE),
        ("Light of the Legion", Keywords::FLYING),
        ("Legion Warboss", Keywords::NONE),
        ("Tajic, Legion's Edge", Keywords::HASTE),
        ("Truefire Captain", Keywords::NONE),
    ] {
        let mut game = scenario(P);
        let mentor = put(&mut game, P, name, Zone::Battlefield);
        let recruit = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        let equal = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let idle = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[equal as usize].growth.power =
            game.object_view(mentor).power - game.object_view(equal).power;
        assert!(game.keywords(mentor).contains(printed_keywords), "{name}");
        let mut attackers = vec![mentor, recruit, equal];
        game.begin_step(Step::BeginCombat);
        game.give_priority();
        match name {
            "Aurelia, Exemplar of Justice" => {
                act(&mut game, Action::Pass);
                act(&mut game, Action::FinishTargets);
                settle(&mut game);
            }
            "Legion Warboss" => {
                act(&mut game, Action::Pass);
                settle(&mut game);
                let [goblin]: [ObjectView; 1] = tokens(&game, GOBLIN).try_into().unwrap();
                attackers.push(goblin.id);
            }
            _ => {}
        }
        declare_attackers(&mut game, &attackers);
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
    let tap_enemy = Action::TapMana { card: enemy };
    let mut enemy_priority = game.clone();
    act(&mut enemy_priority, Action::Pass);
    assert_eq!(enemy_priority.actor(), Some(Q));
    reject(&mut enemy_priority, tap_enemy.clone());
    enemy_priority.move_object(demotion, Zone::Graveyard);
    act(&mut enemy_priority, tap_enemy);

    game.move_object(demotion, Zone::Graveyard);
    assert!(game.can_block_pair(enemy, elk));

    play(&mut game, P, "Luminous Bonds", Some(Target::Card(elk)));
    assert!(!game.can_declare_attacker(P, elk));
    act(&mut game, Action::TapMana { card: elk });
    assert!(game.object_view(elk).tapped);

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

#[test]
fn citywide_bust_cast_uses_current_toughness_on_both_battlefields() {
    let mut game = scenario(P);
    let threshold = put(&mut game, P, "Wall of Runes", Zone::Battlefield);
    let boosted = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let smaller = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let bust = put(&mut game, P, "Citywide Bust", Zone::Hand);
    cast(&mut game, bust, None);
    game.add_counter(boosted, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert_eq!(game.object_view(threshold).zone, Zone::Graveyard);
    assert_eq!(game.object_view(boosted).zone, Zone::Graveyard);
    assert_eq!(game.object_view(smaller).zone, Zone::Battlefield);
}

#[test]
fn arclight_phoenix_counts_actual_instants_and_sorceries_before_combat() {
    for spells in [2, 3] {
        let mut game = scenario(P);
        let bird = put(&mut game, P, "Arclight Phoenix", Zone::Graveyard);
        for _ in 0..spells {
            play(&mut game, P, "Shock", Some(Target::Player(Q)));
        }
        game.begin_step(Step::BeginCombat);
        game.give_priority();
        act(&mut game, Action::Pass);
        settle(&mut game);
        assert_eq!(
            game.object_view(bird).zone,
            if spells == 3 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if spells == 3 {
            assert!(
                game.keywords(bird)
                    .contains(Keywords::FLYING.union(Keywords::HASTE))
            );
        }
    }
}

#[test]
fn red_mentor_pump_and_attack_requirements_use_declared_attackers() {
    for (name, target_power) in [
        ("Barging Sergeant", 2),
        ("Goblin Banneret", 2),
        ("Wojek Bodyguard", 2),
    ] {
        let mut game = scenario(P);
        let source = play(&mut game, P, name, None);
        let candidate = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        assert_eq!(game.object_view(candidate).power, target_power);
        match name {
            "Barging Sergeant" => assert!(game.keywords(source).contains(Keywords::HASTE)),
            "Goblin Banneret" => {
                activate(&mut game, source, 0, None);
                settle(&mut game);
                assert_eq!(game.object_view(source).power, 3);
                game.state.objects[source as usize].summoning_sick = false;
            }
            "Wojek Bodyguard" => game.state.objects[source as usize].summoning_sick = false,
            _ => unreachable!(),
        }
        if name == "Wojek Bodyguard" {
            game.begin_step(Step::BeginCombat);
            game.give_priority();
            pass_to(&mut game, Pending::Attackers);
            act(&mut game, Action::Attack { card: source });
            reject(&mut game, Action::FinishAttackers);
            act(&mut game, Action::Attack { card: candidate });
            act(&mut game, Action::FinishAttackers);
        } else {
            attack(&mut game, &[source, candidate]);
        }
        act(&mut game, select(candidate));
        settle(&mut game);
        assert_eq!(
            game.counter_count(candidate, CounterKind::PlusOne),
            1,
            "{name}"
        );
    }
    let mut game = scenario(P);
    let courier = play(&mut game, P, "Torch Courier", None);
    let ally = play(&mut game, P, "Grizzly Bears", None);
    assert!(game.keywords(courier).contains(Keywords::HASTE));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: courier,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut game, select(courier));
    act(&mut game, select(ally));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(courier).zone, Zone::Graveyard);
    assert!(game.can_declare_attacker(P, ally));
}

#[test]
fn wojek_bodyguard_requires_a_second_blocker_even_on_a_different_attacker() {
    let mut game = scenario(Q);
    let bodyguard = put(&mut game, P, "Wojek Bodyguard", Zone::Battlefield);
    let partner = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, &[first, second]);
    pass_to(&mut game, Pending::Blockers);

    act(
        &mut game,
        Action::Block {
            blocker: bodyguard,
            attacker: first,
        },
    );
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker: partner,
            attacker: second,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks, [(bodyguard, first), (partner, second)]);
}

#[test]
fn book_devourer_redraws_its_actual_discarded_hand() {
    let mut game = scenario(P);
    let book = put(&mut game, P, "Book Devourer", Zone::Battlefield);
    let hand = ["Forest", "Mountain"].map(|name| put(&mut game, P, name, Zone::Hand));
    assert!(game.keywords(book).contains(Keywords::TRAMPLE));
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(book),
        target: Target::Player(Q),
        amount: 4,
        combat: true,
        preventable: true,
    }]);
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert!(
        hand.iter()
            .all(|&id| declined.object_view(id).zone == Zone::Hand)
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    for card in hand {
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    assert!(
        hand.iter()
            .all(|&id| game.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(game.hand_count(P), 2);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn red_damage_spells_respect_recipient_amount_and_uncounterability() {
    let mut game = scenario(P);
    let durable = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    game.add_counter(durable, CounterKind::PlusOne, 5);
    let command = put(&mut game, P, "Command the Storm", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: command });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    act(&mut game, select(durable));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(durable).damage, 5);
    let wall = put(&mut game, Q, "Wall of Runes", Zone::Battlefield);
    play(&mut game, P, "Lava Coil", Some(Target::Card(wall)));
    assert_eq!(game.object_view(wall).zone, Zone::Exile);
    let bolt_life = player_life(&game, Q);
    play(&mut game, P, "Precision Bolt", Some(Target::Player(Q)));
    assert_eq!(player_life(&game, Q), bolt_life - 3);

    let blaze = put(&mut game, P, "Inescapable Blaze", Zone::Hand);
    let cancel = put(&mut game, Q, "Cancel", Zone::Hand);
    cast(&mut game, blaze, Some(Target::Player(Q)));
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(blaze)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(blaze).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(player_life(&game, Q), bolt_life - 9);
}

fn complete_jump_start(game: &mut Game, discard: CardId) {
    let discard = game.object_ref(discard);
    for _ in 0..16 {
        if game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::PayCosts { .. }
                    | Action::FinishTargets
                    | Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::ChooseSpellCost { .. }
            ) || *action == Action::ChooseAdditionalCost { object: discard }
        });
    }
    panic!("jump-start did not complete its additional cost");
}

#[test]
fn printed_red_jump_start_discards_exactly_one_card_and_exiles_the_spell() {
    for name in [
        "Direct Current",
        "Gravitic Punch",
        "Maximize Velocity",
        "Risk Factor",
    ] {
        let mut game = scenario(P);
        let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, P, name, Zone::Graveyard);
        let announce = Action::AnnounceJumpStart {
            object: game.object_ref(spell),
            face: CastFace::Normal,
            method: CastMethod::Normal,
            flash_surcharge: false,
        };
        reject(&mut game, announce.clone());
        let discard = put(&mut game, P, "Forest", Zone::Hand);
        let keep = put(&mut game, P, "Island", Zone::Hand);
        let life = player_life(&game, Q);
        act(&mut game, announce);
        if matches!(name, "Gravitic Punch" | "Maximize Velocity") {
            act(&mut game, select(creature));
        }
        if name != "Maximize Velocity" {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(Q),
                },
            );
        }
        complete_jump_start(&mut game, discard);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard, "{name}");
        assert_eq!(game.object_view(keep).zone, Zone::Hand, "{name}");
        if name == "Risk Factor" {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(Q));
            let mut refused = game.clone();
            act(&mut refused, Action::ChooseOptional { accept: false });
            settle(&mut refused);
            assert_eq!(refused.hand_count(P), 4);
            assert_eq!(player_life(&refused, Q), life);
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile, "{name}");
        match name {
            "Direct Current" | "Gravitic Punch" => assert_eq!(player_life(&game, Q), life - 2),
            "Maximize Velocity" => {
                assert_eq!(stats(&game, creature), (3, 3));
                assert!(game.keywords(creature).contains(Keywords::HASTE));
            }
            "Risk Factor" => assert_eq!(player_life(&game, Q), life - 4),
            _ => unreachable!(),
        }
    }
}

#[test]
fn red_cast_observers_measure_the_real_spell_and_its_colors() {
    for (name, power, life_loss, intrinsic) in [
        ("Electrostatic Field", 0, 1, Keywords::DEFENDER),
        ("Erratic Cyclops", 5, 0, Keywords::TRAMPLE),
        ("Fire Urchin", 2, 0, Keywords::TRAMPLE),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let creature = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let life = player_life(&game, Q);
        play(
            &mut game,
            P,
            "Command the Storm",
            Some(Target::Card(creature)),
        );
        assert_eq!(game.object_view(source).power, power, "{name}");
        assert_eq!(player_life(&game, Q), life - life_loss, "{name}");
        assert!(game.keywords(source).contains(intrinsic));
    }

    let mut game = scenario(P);
    let steam = put(&mut game, P, "Runaway Steam-Kin", Zone::Battlefield);
    play(&mut game, P, "Grizzly Bears", None);
    assert_eq!(game.counter_count(steam, CounterKind::PlusOne), 0);
    for _ in 0..4 {
        play(&mut game, P, "Shock", Some(Target::Player(Q)));
    }
    assert_eq!(game.counter_count(steam, CounterKind::PlusOne), 3);
    let red = game.state.players[P.index()].mana[3];
    choose(&mut game, |action| {
        matches!(action,
            Action::ActivateMana { card, .. } | Action::AnnounceMana { card, .. } if *card == steam
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.counter_count(steam, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[P.index()].mana[3], red + 3);

    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Smelt-Ward Minotaur", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(Q)));
    act(&mut game, select(enemy));
    settle(&mut game);
    assert!(!game.can_block_pair(enemy, attacker));
    let boar = put(&mut game, P, "Rubblebelt Boar", Zone::Hand);
    cast(&mut game, boar, None);
    pass_pair(&mut game);
    act(&mut game, select(enemy));
    settle(&mut game);
    assert_eq!(stats(&game, enemy), (4, 2));
}

#[test]
fn experimental_frenzy_exchanges_hand_access_for_private_top_library_play() {
    let mut game = scenario(P);
    let provider = play(&mut game, P, "Experimental Frenzy", None);
    let spell = put(&mut game, P, "Shock", Zone::Hand);
    let land = put(&mut game, P, "Mountain", Zone::Hand);
    let top_spell = put(&mut game, P, "Shock", Zone::Library);
    let top_land = put(&mut game, P, "Mountain", Zone::Library);
    reject(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::PlayLand { card: land });
    assert_eq!(
        game.observe(P).known_library_top[P.index()]
            .unwrap()
            .object
            .card,
        top_land
    );
    assert!(game.observe(Q).known_library_top[P.index()].is_none());
    act(&mut game, Action::PlayLand { card: top_land });
    let life = player_life(&game, Q);
    announce(&mut game, top_spell, &[Target::Player(Q)]);
    settle(&mut game);
    assert_eq!(player_life(&game, Q), life - 2);
    activate(&mut game, provider, 0, None);
    settle(&mut game);
    assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: spell })
    );
}

#[test]
fn goblin_cratermaker_chooses_mode_before_legal_targets_and_pays_sacrifice() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Goblin Cratermaker", Zone::Battlefield);
    let green = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, Q, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, Q, "Forest", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let mut damage = game.clone();
    act(&mut damage, Action::ChooseMode { mode: 0 });
    reject(&mut damage, select(artifact));
    act(&mut damage, select(green));
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.object_view(green).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(&mut game, select(green));
    reject(&mut game, select(land));
    act(&mut game, select(artifact));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
}

#[test]
fn red_combat_abilities_follow_the_actual_attacking_and_blocking_pair() {
    let mut game = scenario(P);
    let locksmith = put(&mut game, P, "Goblin Locksmith", Zone::Battlefield);
    let wall = put(&mut game, Q, "Wall of Runes", Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, &[locksmith]);
    settle(&mut game);
    assert!(!game.can_block_pair(wall, locksmith));
    assert!(game.can_block_pair(ordinary, locksmith));

    let mut game = scenario(P);
    let whelp = put(&mut game, P, "Hellkite Whelp", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, &[whelp]);
    reject(&mut game, select(friendly));
    act(&mut game, select(enemy));
    settle(&mut game);
    assert_eq!(game.object_view(enemy).damage, 1);

    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Ornery Goblin", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    attack(&mut game, &[attacker]);
    pass_to(&mut game, Pending::Blockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(game.object_view(blocker).damage, 1);

    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    play(&mut game, P, "Cosmotronic Wave", None);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    let later = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert!(!game.can_block_pair(later, attacker));
}

#[test]
fn legion_warboss_gives_replaced_entrants_haste_and_requires_their_attack() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Legion Warboss", Zone::Battlefield);
    play(&mut game, P, "Divine Visitation", None);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    let [token]: [ObjectView; 1] = tokens(&game, ANGEL).try_into().unwrap();
    assert!(token.keywords.contains(Keywords::HASTE));
    pass_to(&mut game, Pending::Attackers);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: token.id });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn street_riot_and_fresh_faced_recruit_follow_the_current_turn() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 6];
    let recruit = play(&mut game, P, "Fresh-Faced Recruit", None);
    game.state.players[P.index()].mana = [8; 6];
    play(&mut game, P, "Street Riot", None);
    assert_eq!(stats(&game, recruit), (3, 1));
    assert!(
        game.keywords(recruit)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    );
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, late), (3, 2));
    game.state.active = Q;
    assert_eq!(stats(&game, recruit), (2, 1));
    assert!(
        !game
            .keywords(recruit)
            .intersects(Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE))
    );
}

#[test]
fn boros_combat_rewards_own_attackers_and_the_defending_player() {
    let mut game = scenario(P);
    let aurelia = put(
        &mut game,
        P,
        "Aurelia, Exemplar of Justice",
        Zone::Battlefield,
    );
    let both = put(&mut game, P, "Boros Challenger", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    reject(&mut game, select(enemy));
    act(&mut game, select(both));
    finish_targets(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, both), (4, 3));
    assert!(
        game.keywords(both)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    assert!(game.keywords(aurelia).contains(Keywords::FLYING));

    let mut game = scenario(P);
    let sergeant = put(&mut game, P, "Garrison Sergeant", Zone::Battlefield);
    put(&mut game, Q, "Orzhov Guildgate", Zone::Battlefield);
    assert!(!game.keywords(sergeant).contains(Keywords::DOUBLE_STRIKE));
    let gate = put(&mut game, P, "Orzhov Guildgate", Zone::Hand);
    act(&mut game, Action::PlayLand { card: gate });
    assert!(game.keywords(sergeant).contains(Keywords::DOUBLE_STRIKE));
    let knight = play(&mut game, P, "Skyknight Legionnaire", None);
    assert!(
        game.keywords(knight)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );

    let mut game = scenario(P);
    let dropper = put(&mut game, P, "Hammer Dropper", Zone::Battlefield);
    let cutter = put(&mut game, P, "Swathcutter Giant", Zone::Battlefield);
    let smaller = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let defender = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);
    attack(&mut game, &[dropper, cutter, smaller]);
    for _ in 0..3 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    reject(&mut game, select(cutter));
    act(&mut game, select(smaller));
    settle(&mut game);
    assert_eq!(game.counter_count(smaller, CounterKind::PlusOne), 1);
    assert!(!game.object_view(cutter).tapped);
    assert_eq!(game.object_view(defender).zone, Zone::Graveyard);
}

#[test]
fn boros_activated_abilities_pay_their_own_mana_and_tap_costs() {
    let mut game = scenario(P);
    let guildmage = put(&mut game, P, "Legion Guildmage", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let old = player_life(&game, Q);
    let mut damage = game.clone();
    activate(&mut damage, guildmage, 0, None);
    settle(&mut damage);
    assert!(damage.object_view(guildmage).tapped);
    assert_eq!(player_life(&damage, Q), old - 3);
    reject(
        &mut damage,
        Action::AnnounceActivate {
            card: guildmage,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut game, guildmage, 1, Some(Target::Card(enemy)));
    settle(&mut game);
    assert!(game.object_view(enemy).tapped && game.object_view(guildmage).tapped);
    assert_eq!(player_life(&game, Q), old);

    let challenger = put(&mut game, P, "Boros Challenger", Zone::Battlefield);
    activate(&mut game, challenger, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, challenger), (3, 4));

    let tajic = put(&mut game, P, "Tajic, Legion's Edge", Zone::Battlefield);
    activate(&mut game, tajic, 0, None);
    settle(&mut game);
    assert!(
        game.keywords(tajic)
            .contains(Keywords::HASTE.union(Keywords::FIRST_STRIKE))
    );
    game.add_counter(tajic, CounterKind::PlusOne, 1);
    play(&mut game, P, "Shock", Some(Target::Card(tajic)));
    assert_eq!(game.object_view(tajic).damage, 2);
    play(&mut game, P, "Shock", Some(Target::Card(challenger)));
    assert_eq!(game.object_view(challenger).damage, 0);
}

#[test]
fn chance_for_glory_shields_the_resolved_cohort_and_loses_at_its_extra_end_step() {
    let mut game = scenario(P);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    play(&mut game, P, "Chance for Glory", None);
    let late = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(recipient).contains(Keywords::INDESTRUCTIBLE));
    assert!(!game.keywords(late).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(game.observe(P).turn_schedule.unwrap().pending.len(), 1);

    game.state.step = Step::End;
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(game.state.active, P);
    assert!(!game.observe(P).damage_prevention_prohibited);
    assert!(game.keywords(recipient).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(game.outcome(), None);

    game.state.step = Step::Main2;
    game.give_priority();
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(Q)));
}

#[test]
fn boros_damage_and_modal_effects_use_actual_recipients() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    let tall = put(&mut game, P, "Wall of Runes", Zone::Battlefield);
    let small = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    play(&mut game, P, "Justice Strike", Some(Target::Card(victim)));
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

    let clarion = put(&mut game, P, "Deafening Clarion", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: clarion });
    act(&mut game, Action::ChooseMode { mode: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
    assert_eq!(game.object_view(tall).damage, 3);
    assert!(game.keywords(tall).contains(Keywords::LIFELINK));

    let captain = put(&mut game, P, "Truefire Captain", Zone::Battlefield);
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(tall),
        target: Target::Card(captain),
        amount: 2,
        combat: false,
        preventable: true,
    }]);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(player_life(&game, Q), 18);
}

fn play_split(game: &mut Game, card: CardId, half: SplitHalf, target: Option<Target>) {
    act(
        game,
        Action::AnnounceSplit {
            card,
            half,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    pay(game);
    settle(game);
}

#[test]
fn boros_split_faces_use_their_distinct_costs_targets_and_effects() {
    for white in [true, false] {
        let mut game = scenario(P);
        let target = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let split = put(&mut game, P, "Integrity // Intervention", Zone::Hand);
        game.state.players[P.index()].mana = if white {
            [1, 0, 0, 0, 0, 0]
        } else {
            [0, 0, 0, 1, 0, 0]
        };
        play_split(
            &mut game,
            split,
            SplitHalf::Left,
            Some(Target::Card(target)),
        );
        assert_eq!(stats(&game, target), (4, 4));
    }
    let mut game = scenario(P);
    let split = put(&mut game, P, "Integrity // Intervention", Zone::Hand);
    play_split(&mut game, split, SplitHalf::Right, Some(Target::Player(Q)));
    assert_eq!(player_life(&game, Q), 17);
    assert_eq!(player_life(&game, P), 23);

    let mut game = scenario(P);
    let split = put(&mut game, P, "Response // Resurgence", Zone::Hand);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[ally as usize].tapped = true;
    play_split(&mut game, split, SplitHalf::Right, None);
    assert!(game.object_view(ally).tapped);
    assert!(
        game.keywords(ally)
            .contains(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE))
    );
    assert_eq!(
        game.observe(P).inserted_phases.unwrap(),
        [Step::BeginCombat, Step::Main2, Step::BeginCombat]
    );

    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let split = put(&mut game, P, "Response // Resurgence", Zone::Hand);
    attack(&mut game, &[attacker]);
    act(&mut game, Action::Pass);
    game.state.players[P.index()].mana = [1, 0, 0, 1, 0, 0];
    play_split(
        &mut game,
        split,
        SplitHalf::Left,
        Some(Target::Card(attacker)),
    );
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn canonical_boros_reprints_use_their_existing_combat_rules() {
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0, 0, 0, 3, 0, 0];
    let halberdier = play(&mut game, P, "Fearless Halberdier", None);
    assert_eq!(stats(&game, halberdier), (3, 2));
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);

    let mut game = scenario(P);
    let hawk = put(&mut game, P, "Healer's Hawk", Zone::Battlefield);
    let vindicator = put(&mut game, P, "Swiftblade Vindicator", Zone::Battlefield);
    let halberdier = put(&mut game, P, "Fearless Halberdier", Zone::Battlefield);
    assert!(
        game.keywords(hawk)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    assert!(
        game.keywords(vindicator).contains(
            Keywords::DOUBLE_STRIKE
                .union(Keywords::VIGILANCE)
                .union(Keywords::TRAMPLE)
        )
    );
    attack(&mut game, &[hawk, vindicator, halberdier]);
    assert!(!game.object_view(vindicator).tapped);
    let mut damage_totals = vec![player_life(&game, Q)];
    for _ in 0..36 {
        if game.state.step == Step::Main2 && game.state.pending == Pending::Priority {
            break;
        }
        match game.state.pending {
            Pending::Priority => act(&mut game, Action::Pass),
            Pending::Blockers => act(&mut game, Action::FinishBlockers),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    &mut game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            ref other => panic!("unexpected combat state {other:?}"),
        }
        let next = player_life(&game, Q);
        if damage_totals.last() != Some(&next) {
            damage_totals.push(next);
        }
    }
    assert_eq!(game.state.step, Step::Main2);
    assert_eq!(damage_totals, [20, 19, 14]);
    assert_eq!(player_life(&game, P), 21);

    game.state.players[P.index()].mana = [0, 0, 0, 2, 0, 0];
    play(&mut game, P, "Sure Strike", Some(Target::Card(halberdier)));
    assert_eq!(stats(&game, halberdier), (6, 2));
    assert!(game.keywords(halberdier).contains(Keywords::FIRST_STRIKE));
}
