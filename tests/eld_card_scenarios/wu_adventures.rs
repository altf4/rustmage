//! Both faces are cast from the same card. A spell that loses every target
//! never grants permission to cast the creature from exile.
use crate::common::*;

fn front(g: &mut Game, name: &str, inset: &str) -> CardId {
    let id = put(g, P0, name, Zone::Hand);
    let card = g.object_view(id).card;
    let spell = card.adventure_spell().unwrap();
    assert_eq!(spell.name(), inset);
    assert_eq!(spell.adventure_parent(), Some(card));
    assert!(spell.has_subtype("Adventure"));
    id
}

#[test]
fn dizzying_swoop_handles_zero_partial_and_lost_targets_before_tactician_replay() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Ardenvale Tactician", "Dizzying Swoop");
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let spare = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    branch(&mut g, Action::AnnounceAdventure { card });
    let mut zero = g.clone();
    branch(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(card).zone, Zone::Exile);
    assert!(!zero.object_view(own).tapped);
    branch(&mut g, target(own));
    reject(&mut g, target(own));
    aim(&mut g, Target::Card(enemy));
    reject(&mut g, target(spare));
    let price = g.mana_payment_domain().unwrap();
    assert_eq!((price.required, price.generic), ([1, 0, 0, 0, 0, 0], 1));
    pay(&mut g);
    let mut both = g.clone();
    settle(&mut both);
    assert!(both.object_view(own).tapped && both.object_view(enemy).tapped);
    assert!(!both.object_view(spare).tapped);
    g.move_object(own, Zone::Graveyard);
    let mut lost = g.clone();
    lost.move_object(enemy, Zone::Hand);
    settle(&mut lost);
    assert_eq!(lost.object_view(card).zone, Zone::Graveyard);
    reject(&mut lost, Action::AnnounceExile { card });
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (2, 3));
    assert!(g.keywords(card).contains(Keywords::FLYING));
}

#[test]
fn guidemother_and_squire_offer_distinct_temporary_combat_bonuses() {
    for (name, inset, bonus, body, flying) in [
        (
            "Faerie Guidemother",
            "Gift of the Fae",
            (4, 3),
            (1, 1),
            true,
        ),
        ("Silverflame Squire", "On Alert", (4, 4), (2, 1), false),
    ] {
        let mut g = scenario(P0);
        let card = front(&mut g, name, inset);
        let recipient = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
        g.state.objects[recipient as usize].tapped = true;
        adventure(&mut g, card, Some(Target::Card(recipient)));
        settle(&mut g);
        assert_eq!(stats(&g, recipient), bonus);
        assert_eq!(g.object_view(recipient).tapped, flying);
        assert_eq!(g.keywords(recipient).contains(Keywords::FLYING), flying);
        recast(&mut g, card);
        assert_eq!(stats(&g, card), body);
        assert_eq!(g.keywords(card).contains(Keywords::FLYING), flying);
        g.state.step = Step::End;
        pass_pair(&mut g);
        assert_eq!(stats(&g, recipient), (2, 2));
        assert!(!g.keywords(recipient).contains(Keywords::FLYING));
    }
}

#[test]
fn chop_down_rechecks_power_and_giant_killer_pays_to_tap_a_creature() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Giant Killer", "Chop Down");
    let small = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let large = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    g.add_counter(large, CounterKind::PlusOne, 1);
    branch(&mut g, Action::AnnounceAdventure { card });
    reject(&mut g, target(small));
    aim(&mut g, Target::Card(large));
    pay(&mut g);
    let mut shrunk = g.clone();
    shrunk.set_counters(large, Counters::default());
    settle(&mut shrunk);
    assert!(shrunk.on_battlefield(large));
    assert_eq!(shrunk.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(large).zone, Zone::Graveyard);
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (1, 2));
    reject(&mut g, activate(card, 0));
    g.state.objects[card as usize].summoning_sick = false;
    branch(&mut g, activate(card, 0));
    aim(&mut g, Target::Card(small));
    reject(
        &mut g,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    pay(&mut g);
    assert!(g.object_view(card).tapped);
    settle(&mut g);
    assert!(g.object_view(small).tapped);
}

#[test]
fn rider_creates_a_vigilant_knight_and_cast_off_spares_only_giants() {
    let mut g = scenario(P0);
    let unicorn = front(&mut g, "Lonesome Unicorn", "Rider in Need");
    let giant = front(&mut g, "Realm-Cloaked Giant", "Cast Off");
    adventure(&mut g, unicorn, None);
    settle(&mut g);
    let made = tokens(&g, P0);
    assert_eq!(made.len(), 1);
    let knight = &made[0];
    assert_eq!(stats(&g, knight.id), (2, 2));
    assert!(knight.has_subtype("Knight") && knight.keywords.contains(Keywords::VIGILANCE));
    assert_eq!(knight.colors, 1);
    recast(&mut g, unicorn);
    assert_eq!(stats(&g, unicorn), (3, 3));
    assert!(g.keywords(unicorn).contains(Keywords::VIGILANCE));
    let other = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let native = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let changeling = put(&mut g, P0, "Masked Vandal", Zone::Battlefield);
    adventure(&mut g, giant, None);
    settle(&mut g);
    assert!(!g.on_battlefield(knight.id));
    for id in [unicorn, other] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(native) && g.on_battlefield(changeling));
    recast(&mut g, giant);
    assert_eq!(stats(&g, giant), (7, 7));
    assert!(g.keywords(giant).contains(Keywords::VIGILANCE));
}

#[test]
fn usher_to_safety_returns_even_a_controlled_land_to_its_owner() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Shepherd of the Flock", "Usher to Safety");
    let theirs = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P1, "Forest", Zone::Battlefield);
    g.record_control(g.object_ref(land), P0, None);
    branch(&mut g, Action::AnnounceAdventure { card });
    reject(&mut g, target(theirs));
    aim(&mut g, Target::Card(land));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(
        (g.object_view(land).zone, g.hand_count(P1)),
        (Zone::Hand, 1)
    );
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (3, 1));
    assert!(!g.object_view(card).card.has_rules_abilities());
}

#[test]
fn bring_to_life_animates_only_a_controlled_noncreature_artifact_before_counters() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Animating Faerie", "Bring to Life");
    let artifact = put(&mut g, P0, "Short Bow", Zone::Battlefield);
    let wrong = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    let creature = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    branch(&mut g, Action::AnnounceAdventure { card });
    for id in [wrong, creature] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(artifact));
    pay(&mut g);
    settle(&mut g);
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (2, 2));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    for _ in 0..2 {
        assert_eq!(g.object_view(artifact).kinds & 17, 17);
        assert_eq!(stats(&g, artifact), (4, 4));
        assert_eq!(g.counter_count(artifact, CounterKind::PlusOne), 4);
        g.state.step = Step::End;
        pass_pair(&mut g);
    }
}

#[test]
fn petty_theft_bounces_only_opposing_nonlands_and_borrower_blocks_only_flyers() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Brazen Borrower", "Petty Theft");
    let own = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P1, "Island", Zone::Battlefield);
    let artifact = put(&mut g, P1, "Short Bow", Zone::Battlefield);
    branch(&mut g, Action::AnnounceAdventure { card });
    reject(&mut g, target(own));
    reject(&mut g, target(land));
    aim(&mut g, Target::Card(artifact));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Hand);
    let ground = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let air = put(&mut g, P1, "Serra Angel", Zone::Battlefield);
    g.state.active = P1;
    g.state.priority = P1;
    attack(&mut g, &[ground, air]);
    act(&mut g, Action::Pass);
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (3, 1));
    assert!(
        g.keywords(card)
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: ground,
            blocker: card,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker: air,
            blocker: card,
        },
    );
}

#[test]
fn granted_privately_chooses_a_noncreature_and_fae_discards_two_to_return() {
    let setup = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Island; 7]],
            seed: 731,
            starting_player: P0,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [
                vec![
                    Card::from_name("Bear Cub").unwrap(),
                    Card::Forest,
                    Card::from_name("Opt").unwrap(),
                ],
                vec![],
            ],
        },
    )
    .unwrap();
    let mut g = scenario(P0);
    g.state.outside_game = setup.state.outside_game;
    let card = front(&mut g, "Fae of Wishes", "Granted");
    adventure(&mut g, card, None);
    pass_pair(&mut g);
    assert!(g.observe(P1).outside_choice.unwrap().pool.is_none());
    reject(&mut g, Action::ChooseOutsideCard { index: 0 });
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineOutsideCards);
    settle(&mut decline);
    assert_eq!(decline.hand_count(P0), 0);
    assert_eq!(decline.object_view(card).zone, Zone::Exile);
    branch(&mut g, Action::ChooseOutsideCard { index: 2 });
    settle(&mut g);
    assert_eq!(g.observe(P1).known_hand.len(), 1);
    let first = g.observe(P1).known_hand[0].card;
    assert_eq!(
        (g.object_view(first).name, g.object_view(first).zone),
        ("Opt", Zone::Hand)
    );
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (1, 4));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    reject(&mut g, activate(card, 0));
    let second = put(&mut g, P0, "Island", Zone::Hand);
    branch(&mut g, activate(card, 0));
    let pick = Action::ChooseAdditionalCost {
        object: g.object_ref(first),
    };
    act(&mut g, pick.clone());
    reject(&mut g, pick);
    assert!(g.observe(P1).additional_cost.is_none());
    additional(&mut g, &[second]);
    assert!(g.on_battlefield(card));
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
}

#[test]
fn mesmeric_glare_counts_announced_x_and_allows_a_three_mana_spell() {
    for value in [2, 3] {
        let mut g = scenario(P0);
        let card = front(&mut g, "Hypnotic Sprite", "Mesmeric Glare");
        let spell = put(&mut g, P0, "Shivan Devastator", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseX { value });
        pay(&mut g);
        if value == 3 {
            reject(&mut g, Action::AnnounceAdventure { card });
            continue;
        }
        adventure(&mut g, card, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        recast(&mut g, card);
        assert_eq!(stats(&g, card), (2, 1));
        assert!(g.keywords(card).contains(Keywords::FLYING));
    }
}

#[test]
fn venture_deeper_mills_either_player_then_secretkeeper_enters() {
    for who in [P0, P1] {
        let mut g = scenario(P0);
        let card = front(&mut g, "Merfolk Secretkeeper", "Venture Deeper");
        adventure(&mut g, card, Some(Target::Player(who)));
        settle(&mut g);
        assert_eq!(g.state.players[who.index()].library.len(), 4);
        assert_eq!(g.state.players[who.other().index()].library.len(), 8);
        recast(&mut g, card);
        assert_eq!(stats(&g, card), (0, 4));
        assert!(!g.object_view(card).card.has_rules_abilities());
    }
}

#[test]
fn rage_of_winter_targets_and_queen_freezes_even_an_untargetable_blocker() {
    let mut g = scenario(P0);
    let card = front(&mut g, "Queen of Ice", "Rage of Winter");
    let victim = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let wall = put(&mut g, P1, "Wall of Runes", Zone::Battlefield);
    g.grant_keyword_effects(&[wall], g.object_ref(wall), Keywords::HEXPROOF);
    branch(&mut g, Action::AnnounceAdventure { card });
    reject(&mut g, target(wall));
    aim(&mut g, Target::Card(victim));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(victim).tapped);
    recast(&mut g, card);
    assert_eq!(stats(&g, card), (2, 3));
    g.state.objects[card as usize].summoning_sick = false;
    attack(&mut g, &[card]);
    pass_pair(&mut g);
    branch(
        &mut g,
        Action::Block {
            attacker: card,
            blocker: wall,
        },
    );
    act(&mut g, Action::FinishBlockers);
    pass_pair(&mut g);
    assert_eq!(g.object_view(wall).damage, 2);
    assert!(!g.object_view(wall).tapped);
    settle(&mut g);
    g.state.active = P1;
    for tapped in [true, false] {
        g.untap_active_player();
        assert_eq!(
            [victim, wall].map(|id| g.object_view(id).tapped),
            [tapped; 2]
        );
    }
}
