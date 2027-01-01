//! Magic 2015 white and blue interactions.
use crate::support::*;
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn play(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
    card
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16, recipient: Option<Target>) {
    act(g, activation(card, ability));
    if let Some(target) = recipient {
        act(g, Action::ChooseTarget { target });
    }
    finish_targets(g);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn river_marshal_and_murk_lurker_check_our_land_types_but_can_activate_without_them() {
    let mut g = scenario(P);
    let marshal = play(&mut g, "Dauntless River Marshal");
    let lurker = play(&mut g, "Jorubai Murk Lurker");
    let dual = put(&mut g, Q, "Watery Grave", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, marshal), (2, 1));
    assert_eq!(stats(&g, lurker), (1, 3));
    g.state.players[P.index()].mana = [0, 1, 1, 0, 0, 4];
    activate(&mut g, marshal, 0, Some(Target::Card(enemy)));
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
    activate(&mut g, lurker, 0, Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert!(g.keywords(enemy).contains(Keywords::LIFELINK));
    g.change_controller(g.object_ref(dual), P);
    let island = put(&mut g, P, "Island", Zone::Battlefield);
    assert_eq!(stats(&g, marshal), (3, 2));
    assert_eq!(stats(&g, lurker), (2, 4));
    g.move_object(dual, Zone::Exile);
    assert_eq!(stats(&g, marshal), (3, 2));
    assert_eq!(stats(&g, lurker), (1, 3));
    g.move_object(island, Zone::Graveyard);
    assert_eq!(stats(&g, marshal), (2, 1));
    g.finish_cleanup();
    assert!(!g.keywords(enemy).contains(Keywords::LIFELINK));
}

#[test]
fn paragons_boost_only_other_controlled_creatures_of_the_color_and_grant_a_temporary_keyword() {
    for (name, ally, keyword, index) in [
        (
            "Paragon of New Dawns",
            "Silvercoat Lion",
            Keywords::VIGILANCE,
            0,
        ),
        (
            "Paragon of Gathering Mists",
            "Riverwise Augur",
            Keywords::FLYING,
            1,
        ),
    ] {
        let mut g = scenario(P);
        let friend = put(&mut g, P, ally, Zone::Battlefield);
        let rival = put(&mut g, Q, ally, Zone::Battlefield);
        let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let provider = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(stats(&g, provider), (2, 2));
        assert_eq!(stats(&g, friend), (3, 3));
        assert_eq!(stats(&g, rival), (2, 2));
        assert_eq!(stats(&g, bear), (2, 2));
        let other = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(stats(&g, provider), (3, 3));
        assert_eq!(stats(&g, friend), (4, 4));
        g.state.players[P.index()].mana = [0; 6];
        g.state.players[P.index()].mana[index] = 1;
        act(&mut g, activation(provider, 0));
        for illegal in [provider, bear, rival] {
            reject(&mut g, target(illegal));
        }
        act(&mut g, target(friend));
        finish_targets(&mut g);
        pay(&mut g);
        assert!(g.object_view(provider).tapped);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
        let mut stolen = g.clone();
        stolen.change_controller(stolen.object_ref(friend), Q);
        settle(&mut stolen);
        assert_eq!(stats(&stolen, friend), (2, 2));
        assert!(!stolen.keywords(friend).contains(keyword));
        g.move_object(provider, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(stats(&g, other), (2, 2));
        assert_eq!(stats(&g, friend), (3, 3));
        assert!(g.keywords(friend).contains(keyword));
        g.finish_cleanup();
        assert!(!g.keywords(friend).contains(keyword));
    }
}

#[test]
fn glacial_crasher_accepts_an_opposing_nonbasic_mountain_and_can_always_block() {
    let mut g = scenario(P);
    let crasher = put(&mut g, P, "Glacial Crasher", Zone::Battlefield);
    assert_eq!(stats(&g, crasher), (5, 5));
    assert!(g.keywords(crasher).contains(Keywords::TRAMPLE));
    let mut defending = g.clone();
    defending.state.active = Q;
    let attacker = put(&mut defending, Q, "Bear Cub", Zone::Battlefield);
    attack(&mut defending, &[attacker]);
    passes(&mut defending);
    act(
        &mut defending,
        Action::Block {
            attacker,
            blocker: crasher,
        },
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::Attack { card: crasher });
    let mountain = put(&mut g, Q, "Steam Vents", Zone::Battlefield);
    let mut gone = g.clone();
    gone.move_object(mountain, Zone::Graveyard);
    reject(&mut gone, Action::Attack { card: crasher });
    act(&mut g, Action::Attack { card: crasher });
}

#[test]
fn warden_counts_opponent_owned_exile_once_even_after_the_card_is_hidden() {
    let mut g = scenario(P);
    let warden = play(&mut g, "Warden of the Beyond");
    assert!(g.keywords(warden).contains(Keywords::VIGILANCE));
    put(&mut g, P, "Island", Zone::Exile);
    assert_eq!(stats(&g, warden), (2, 2));
    let stolen = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), P);
    g.move_object(stolen, Zone::Exile);
    assert_eq!(stats(&g, warden), (4, 4));
    let hidden = put(&mut g, Q, "Hill Giant", Zone::Exile);
    g.remember_face_down_exile(g.object_ref(hidden), 1 << Q.index(), None);
    assert_eq!(stats(&g, warden), (4, 4));
    g.move_object(stolen, Zone::Hand);
    assert_eq!(stats(&g, warden), (4, 4));
    assert!(!g.observe(P).objects.iter().any(|row| row.id == hidden));
    g.move_object(hidden, Zone::Hand);
    assert_eq!(stats(&g, warden), (2, 2));
}

#[test]
fn ensoul_keeps_artifact_types_counters_and_flying_and_its_base_can_be_overwritten() {
    let mut g = scenario(P);
    let thopter = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    g.add_counter(thopter, CounterKind::PlusOne, 1);
    let aura = put(&mut g, P, "Ensoul Artifact", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(&mut g, target(bear));
    act(&mut g, target(thopter));
    pay(&mut g);
    settle(&mut g);
    let view = g.object_view(thopter);
    assert_eq!(view.kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(view.colors, 0);
    assert!(view.has_subtype("Thopter") && view.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&g, thopter), (6, 6));
    let jest = put(&mut g, P, "Polymorphist's Jest", Zone::Hand);
    cast(&mut g, jest, Some(Target::Player(Q)));
    settle(&mut g);
    let late = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    for id in [thopter, bear] {
        let frog = g.object_view(id);
        assert!(frog.has_subtype("Frog"));
        assert_eq!(frog.colors, colors::BLUE);
        assert_eq!(frog.keywords, Keywords::NONE);
    }
    assert!(!g.has_subtype(thopter, "Thopter"));
    assert_eq!(g.object_view(thopter).kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(stats(&g, thopter), (2, 2));
    assert_eq!(stats(&g, bear), (1, 1));
    for id in [late, own] {
        assert_eq!(stats(&g, id), (4, 4));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, thopter), (6, 6));
    assert!(g.keywords(thopter).contains(Keywords::FLYING));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, thopter), (1, 3));
}

#[test]
fn mass_calcify_destroys_nonwhite_creatures_on_both_sides_including_ensouled_artifacts() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Mind Stone", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let white = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let gold = put(&mut g, Q, "Skyknight Legionnaire", Zone::Battlefield);
    let aura = put(&mut g, P, "Ensoul Artifact", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(artifact)));
    settle(&mut g);
    assert_eq!(g.object_view(artifact).kinds, ARTIFACT_KIND | CREATURE_KIND);
    assert_eq!(stats(&g, artifact), (5, 5));
    play(&mut g, "Mass Calcify");
    for id in [enemy, artifact, aura] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    for id in [white, gold] {
        assert!(g.on_battlefield(id));
    }
}

fn shock(g: &mut Game, recipient: Target) {
    let card = put(g, P, "Shock", Zone::Hand);
    cast(g, card, Some(recipient));
    settle(g);
}

#[test]
fn steadfast_can_decline_his_target_boost_either_side_or_distribute_two_kinds_of_counters() {
    let mut g = scenario(P);
    let ajani = play(&mut g, "Ajani Steadfast");
    let jace = play(&mut g, "Jace, the Living Guildpact");
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, Q, "Vivien, Arkbow Ranger", Zone::Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 4);
    for recipient in [None, Some(own), Some(enemy)] {
        let mut branch = g.clone();
        activate(&mut branch, ajani, 0, recipient.map(Target::Card));
        settle(&mut branch);
        assert_eq!(branch.counter_count(ajani, CounterKind::Loyalty), 5);
        reject(&mut branch, activation(ajani, 1));
        for id in [own, enemy] {
            if Some(id) == recipient {
                assert_eq!(stats(&branch, id), (3, 3));
                for keyword in [
                    Keywords::FIRST_STRIKE,
                    Keywords::VIGILANCE,
                    Keywords::LIFELINK,
                ] {
                    assert!(branch.keywords(id).contains(keyword));
                }
            } else {
                assert_eq!(stats(&branch, id), (2, 2));
            }
        }
        branch.finish_cleanup();
        for id in [own, enemy] {
            assert_eq!(stats(&branch, id), (2, 2));
            assert_eq!(branch.keywords(id), Keywords::NONE);
        }
    }
    activate(&mut g, ajani, 1, None);
    settle(&mut g);
    assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 2);
    assert_eq!(g.counter_count(jace, CounterKind::Loyalty), 6);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(g.counter_count(own, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
}

#[test]
fn steadfasts_emblem_remains_after_he_spends_his_last_loyalty_and_caps_each_source() {
    let mut g = scenario(P);
    let ajani = play(&mut g, "Ajani Steadfast");
    let jace = play(&mut g, "Jace, the Living Guildpact");
    let creature = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    reject(&mut g, activation(ajani, 2));
    g.add_counter(ajani, CounterKind::Loyalty, 3);
    activate(&mut g, ajani, 2, None);
    settle(&mut g);
    assert_eq!(g.object_view(ajani).zone, Zone::Graveyard);
    for recipient in [
        Target::Player(P),
        Target::Player(P),
        Target::Card(jace),
        Target::Card(creature),
        Target::Player(Q),
    ] {
        shock(&mut g, recipient);
    }
    assert_eq!(g.state.players[P.index()].life, 18);
    assert_eq!(g.counter_count(jace, CounterKind::Loyalty), 4);
    assert_eq!(g.object_view(creature).damage, 2);
    assert_eq!(g.state.players[Q.index()].life, 18);
}

#[test]
fn avacyn_shields_another_creature_or_a_player_or_walker_and_chooses_color_on_resolution() {
    let mut g = scenario(P);
    let angel = play(&mut g, "Avacyn, Guardian Angel");
    assert_eq!(stats(&g, angel), (5, 4));
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    assert!(g.keywords(angel).contains(Keywords::VIGILANCE));
    let walker = play(&mut g, "Jace, the Living Guildpact");
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for (ability, recipient, illegal) in [
        (0, Target::Card(creature), angel),
        (1, Target::Player(Q), creature),
        (1, Target::Card(walker), creature),
    ] {
        let mut branch = g.clone();
        branch.state.players[P.index()].mana = if ability == 0 {
            [1, 0, 0, 0, 0, 1]
        } else {
            [2, 0, 0, 0, 0, 5]
        };
        act(&mut branch, activation(angel, ability));
        reject(&mut branch, target(illegal));
        act(&mut branch, Action::ChooseTarget { target: recipient });
        finish_targets(&mut branch);
        pay(&mut branch);
        assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        passes(&mut branch);
        branch.state.players[P.index()].mana[3] = 2;
        let mut wrong = branch.clone();
        for (game, color, expected) in [
            (&mut wrong, ChoiceColor::Blue, 2),
            (&mut branch, ChoiceColor::Red, 0),
        ] {
            act(game, Action::ChooseResolutionColor { color });
            settle(game);
            shock(game, recipient);
            if expected == 0 {
                shock(game, recipient);
            }
            match recipient {
                Target::Player(p) => assert_eq!(game.state.players[p.index()].life, 20 - expected),
                Target::Card(id) if id == walker => assert_eq!(
                    game.counter_count(id, CounterKind::Loyalty),
                    5 - expected as u64
                ),
                Target::Card(id) => assert_eq!(game.object_view(id).damage, expected),
                _ => unreachable!(),
            }
        }
    }
}

fn block(g: &mut Game, attacker: CardId, blocker: CardId) {
    attack(g, &[attacker]);
    passes(g);
    act(g, Action::Block { attacker, blocker });
    act(g, Action::FinishBlockers);
    settle(g);
}

#[test]
fn walls_gain_only_for_combat_damage_even_if_lethal_or_freeze_only_the_blocked_creature() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let essence = put(&mut g, Q, "Wall of Essence", Zone::Battlefield);
    let frost = put(&mut g, Q, "Wall of Frost", Zone::Battlefield);
    for wall in [essence, frost] {
        assert!(g.keywords(wall).contains(Keywords::DEFENDER));
    }
    let mut frozen = g.clone();
    block(&mut frozen, giant, frost);
    frozen.move_object(frost, Zone::Graveyard);
    frozen.begin_step(Step::Untap);
    assert!(!frozen.untap_active_player());
    assert!(frozen.object_view(giant).tapped);
    assert!(!frozen.untap_active_player());
    assert!(!frozen.object_view(giant).tapped);

    shock(&mut g, Target::Card(essence));
    assert_eq!(g.state.players[Q.index()].life, 20);
    block(&mut g, giant, essence);
    passes(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(essence).zone, Zone::Graveyard);
    assert_eq!(g.state.players[Q.index()].life, 23);
}

fn enchant(g: &mut Game, name: &str, subject: CardId) -> CardId {
    let id = put(g, P, name, Zone::Hand);
    cast(g, id, Some(Target::Card(subject)));
    settle(g);
    assert_eq!(g.object_view(id).attached_to, Some(g.object_ref(subject)));
    id
}

#[test]
fn oppressive_rays_taxes_attacks_blocks_and_activations_only_while_attached() {
    let mut g = scenario(P);
    let marshal = put(&mut g, P, "Dauntless River Marshal", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let rays = enchant(&mut g, "Oppressive Rays", marshal);
    let mut tapping = g.clone();
    tapping.state.players[P.index()].mana = [0, 1, 0, 0, 0, 5];
    reject(&mut tapping, activation(marshal, 0));
    tapping.state.players[P.index()].mana[5] = 6;
    activate(&mut tapping, marshal, 0, Some(Target::Card(giant)));
    settle(&mut tapping);
    assert_eq!(tapping.state.players[P.index()].mana, [0; 6]);
    assert!(tapping.object_view(giant).tapped);

    let three = [0, 0, 0, 0, 0, 3];
    let mut attacking = g.clone();
    attacking.state.players[P.index()].mana = three;
    attack(&mut attacking, &[marshal]);
    reject(&mut attacking, Action::PayAttackCost { payment: [0; 6] });
    act(&mut attacking, Action::PayAttackCost { payment: three });
    assert_eq!(attacking.state.players[P.index()].mana, [0; 6]);
    assert!(attacking.object_view(marshal).tapped);

    g.state.active = Q;
    attack(&mut g, &[giant]);
    passes(&mut g);
    g.state.players[P.index()].mana = [0; 6];
    let block = Action::Block {
        attacker: giant,
        blocker: marshal,
    };
    reject(&mut g, block.clone());
    let mut free = g.clone();
    free.move_object(rays, Zone::Graveyard);
    act(&mut free, block.clone());
    act(&mut free, Action::FinishBlockers);
    assert_eq!(free.state.pending, Pending::Priority);
    g.state.players[P.index()].mana = three;
    act(&mut g, block);
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::PayBlockCost { payment: three });
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.blocks.as_slice(), &[(marshal, giant)]);
}

#[test]
fn boonweaver_searches_the_selected_zones_privately_and_attaches_to_the_exact_giant() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Boonweaver Giant", Zone::Hand);
    let wrong = put(&mut g, P, "Bear Cub", Zone::Hand);
    let land_aura = put(&mut g, P, "Wild Growth", Zone::Hand);
    let foreign = put(&mut g, Q, "Pacifism", Zone::Graveyard);
    let zones = [Zone::Hand, Zone::Graveyard, Zone::Library];
    let auras = zones.map(|zone| put(&mut g, P, "Spectra Ward", zone));
    cast(&mut g, giant, None);
    passes(&mut g);
    assert_eq!(stats(&g, giant), (4, 4));
    let rng = g.state.rng;
    let mut skip = g.clone();
    passes(&mut skip);
    act(&mut skip, Action::ChooseOptional { accept: false });
    assert_eq!(skip.state.rng, rng);
    for (zone, card) in zones.into_iter().zip(auras) {
        let mut branch = g.clone();
        let host = branch.object_ref(giant);
        branch.change_controller(host, Q);
        branch.grant_keyword_effects(&[giant], host, Keywords::HEXPROOF);
        passes(&mut branch);
        act(&mut branch, Action::ChooseOptional { accept: true });
        act(
            &mut branch,
            Action::ChooseGraveyardHandLibrarySearchZones {
                graveyard: zone == Zone::Graveyard,
                hand: zone == Zone::Hand,
                library: zone == Zone::Library,
            },
        );
        reject(&mut branch, Action::ChooseSearch { card: foreign });
        reject(&mut branch, Action::ChooseSearch { card: wrong });
        if zone == Zone::Graveyard {
            reject(&mut branch, Action::FinishSearch);
        }
        if zone == Zone::Library {
            let mut miss = branch.clone();
            act(&mut miss, Action::FinishSearch);
            assert_ne!(miss.state.rng, rng);
            assert_eq!(miss.object_view(card).zone, zone);
        }
        if zone == Zone::Hand {
            let mut illegal = branch.clone();
            act(&mut illegal, Action::ChooseSearch { card: land_aura });
            act(&mut illegal, Action::FinishSearch);
            assert_eq!(illegal.object_view(land_aura).zone, Zone::Hand);
        }
        act(&mut branch, Action::ChooseSearch { card });
        assert_eq!(
            branch.observe(P).hand_library_search.unwrap().selected,
            Some(branch.object_ref(card))
        );
        let public = branch.observe(Q).hand_library_search.unwrap();
        assert!(public.cards.is_none() && public.selected.is_none());
        act(&mut branch, Action::FinishSearch);
        settle(&mut branch);
        assert_eq!(branch.state.rng != rng, zone == Zone::Library);
        assert_eq!(branch.object_view(card).attached_to, Some(host));
        assert_eq!(branch.object_view(card).controller, P);
        assert_eq!(stats(&branch, giant), (6, 6));
    }
    g.move_object(giant, Zone::Exile);
    passes(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(
        &mut g,
        Action::ChooseGraveyardHandLibrarySearchZones {
            graveyard: true,
            hand: true,
            library: true,
        },
    );
    act(&mut g, Action::ChooseSearch { card: auras[0] });
    act(&mut g, Action::FinishSearch);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(auras[0]).zone, Zone::Hand);
}

#[test]
fn spectra_ward_keeps_prior_auras_but_prevents_colored_targeting_and_blocking() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let first = enchant(&mut g, "Blanchwood Armor", bear);
    let ward = enchant(&mut g, "Spectra Ward", bear);
    assert_eq!(stats(&g, bear), (4, 4));
    assert_eq!(g.object_view(first).attached_to, Some(g.object_ref(bear)));
    for name in ["Pacifism", "Murder"] {
        let card = put(&mut g, P, name, Zone::Hand);
        reject(&mut g, Action::AnnounceCast { card });
    }
    let mut ordinary = g.clone();
    ordinary.grant_keyword_effects(
        &[bear],
        ordinary.object_ref(bear),
        Keywords::PROTECTION_WHITE,
    );
    ordinary.state_based_actions();
    assert_eq!(ordinary.object_view(ward).zone, Zone::Graveyard);
    assert_eq!(
        ordinary.object_view(first).attached_to,
        Some(ordinary.object_ref(bear))
    );
    let colored = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    attack(&mut g, &[bear]);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker: bear,
            blocker: colored,
        },
    );
    act(
        &mut g,
        Action::Block {
            attacker: bear,
            blocker: other,
        },
    );
}

fn convoke(g: &mut Game, donors: &[(CardId, ConvokeContribution)]) {
    act(g, Action::BeginConvoke);
    for &(card, contribution) in donors {
        let object = g.object_ref(card);
        act(
            g,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    pay(g);
    assert!(donors.iter().all(|(id, _)| g.object_view(*id).tapped));
}

#[test]
fn devouring_light_can_use_a_blocking_convoker_and_rechecks_combat_status() {
    let mut g = scenario(Q);
    let attacker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.grant_keyword_effects(
        &[attacker],
        g.object_ref(attacker),
        Keywords::INDESTRUCTIBLE,
    );
    let blocker = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let other = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let green = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Devouring Light", Zone::Hand);
    block(&mut g, attacker, blocker);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0; 6];
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(other));
    for id in [attacker, blocker] {
        let mut branch = g.clone();
        act(&mut branch, target(id));
        finish_targets(&mut branch);
        convoke(
            &mut branch,
            &[
                (blocker, ConvokeContribution::White),
                (other, ConvokeContribution::White),
                (green, ConvokeContribution::Generic),
            ],
        );
        assert_eq!(branch.state.blocks.as_slice(), &[(blocker, attacker)]);
        let mut removed = branch.clone();
        removed.remove_from_combat(id, removed.object_ref(id));
        settle(&mut removed);
        assert!(removed.on_battlefield(id));
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn return_to_the_ranks_requires_exactly_x_distinct_small_creatures_and_returns_remaining_targets() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let second = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let card = put(&mut g, P, "Return to the Ranks", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let elf = put(&mut g, P, "Llanowar Elves", Zone::Graveyard);
    let large = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let mut zero = g.clone();
    act(&mut zero, Action::AnnounceCast { card });
    act(&mut zero, Action::ChooseX { value: 0 });
    finish_targets(&mut zero);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(bear).zone, Zone::Graveyard);

    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, target(bear));
    reject(&mut g, Action::FinishTargets);
    for id in [large, land, enemy, bear] {
        reject(&mut g, target(id));
    }
    act(&mut g, target(elf));
    finish_targets(&mut g);
    convoke(
        &mut g,
        &[
            (first, ConvokeContribution::White),
            (second, ConvokeContribution::White),
        ],
    );
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.last().unwrap().mana_value(), 4);
    for lost in [0, 1, 2] {
        let mut branch = g.clone();
        for id in [bear, elf].into_iter().take(lost) {
            branch.move_object(id, Zone::Exile);
            branch.move_object(id, Zone::Graveyard);
        }
        settle(&mut branch);
        assert_eq!(branch.on_battlefield(bear), lost == 0);
        assert_eq!(branch.on_battlefield(elf), lost <= 1);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn seraph_counts_current_creatures_including_itself_only_on_the_battlefield() {
    let mut g = scenario(P);
    let lion = put(&mut g, P, "Silvercoat Lion", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Seraph of the Masses", Zone::Hand);
    g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 4];
    act(&mut g, Action::AnnounceCast { card });
    convoke(
        &mut g,
        &[
            (lion, ConvokeContribution::White),
            (bear, ConvokeContribution::Generic),
        ],
    );
    settle(&mut g);
    assert_eq!(stats(&g, card), (3, 3));
    assert!(g.keywords(card).contains(Keywords::FLYING));
    g.change_controller(g.object_ref(card), Q);
    assert_eq!(stats(&g, card), (2, 2));
    g.move_object(enemy, Zone::Graveyard);
    assert_eq!(stats(&g, card), (1, 1));
    g.move_object(card, Zone::Graveyard);
    let view = g.object_view(card);
    assert_eq!((view.power, view.toughness), (2, 2));
}

#[test]
fn first_response_counts_last_turns_gross_loss_once_on_either_upkeep() {
    let mut g = scenario(P);
    shock(&mut g, Target::Player(P));
    shock(&mut g, Target::Player(P));
    g.gain_life(P, 8);
    play(&mut g, "First Response");
    put(&mut g, Q, "First Response", Zone::Battlefield);
    for (active, expected) in [(Q, 1), (P, 2), (Q, 2)] {
        g.begin_step(Step::End);
        g.give_priority();
        passes(&mut g);
        assert_eq!(g.state.step, Step::Upkeep);
        assert_eq!(g.state.active, active);
        settle(&mut g);
        let tokens: Vec<_> = g.controlled_token_ids(P).collect();
        assert_eq!(tokens.len(), expected);
        assert_eq!(g.controlled_token_ids(Q).count(), 0);
        for token in tokens {
            assert_eq!(stats(&g, token), (1, 1));
            let view = g.object_view(token);
            assert!(view.has_subtype("Soldier"));
            assert_eq!(view.colors, colors::WHITE);
        }
        if expected == 1 {
            let spell = put(&mut g, Q, "Shock", Zone::Hand);
            g.state.players[Q.index()].mana[3] = 1;
            cast(&mut g, spell, Some(Target::Player(P)));
            settle(&mut g);
        }
    }
}

#[test]
fn archangel_checks_life_both_on_entry_and_on_resolution_and_causes_a_real_life_gain() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Ajani's Pridemate", Zone::Battlefield);
    let angel = put(&mut g, P, "Resolute Archangel", Zone::Hand);
    let mut healthy = g.clone();
    cast(&mut healthy, angel, None);
    passes(&mut healthy);
    assert!(healthy.state.stack.is_empty());
    g.state.players[P.index()].life = 12;
    cast(&mut g, angel, None);
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut above = g.clone();
    above.gain_life(P, 10);
    settle(&mut above);
    assert_eq!(above.state.players[P.index()].life, 22);
    settle(&mut g);
    assert_eq!(stats(&g, angel), (4, 4));
    assert!(g.keywords(angel).contains(Keywords::FLYING));
    assert_eq!(g.state.players[P.index()].life, 20);
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 1);
}

#[test]
fn flashing_in_the_gryff_suppresses_its_own_entry_and_the_opponents_but_leaves_older_triggers() {
    let mut g = scenario(Q);
    let angel = put(&mut g, Q, "Resolute Archangel", Zone::Hand);
    let gryff = put(&mut g, P, "Hushwing Gryff", Zone::Hand);
    put(&mut g, P, "Spirit Bonds", Zone::Battlefield);
    g.state.players[Q.index()].life = 10;
    cast(&mut g, angel, None);
    for before_entry in [true, false] {
        let mut branch = g.clone();
        if !before_entry {
            passes(&mut branch);
        }
        act(&mut branch, Action::Pass);
        cast(&mut branch, gryff, None);
        passes(&mut branch);
        assert_eq!(branch.state.stack.len(), 1);
        assert_eq!(stats(&branch, gryff), (2, 1));
        assert!(branch.keywords(gryff).contains(Keywords::FLYING));
        settle(&mut branch);
        assert!(branch.on_battlefield(angel));
        assert_eq!(
            branch.state.players[Q.index()].life,
            if before_entry { 10 } else { 20 }
        );
        assert_eq!(branch.controlled_token_ids(P).count(), 0);
    }
}

#[test]
fn kitefins_tap_an_opposing_target_for_self_and_each_friendly_token() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Kapsho Kitefins", Zone::Hand);
    let targets = [0; 3].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
    cast(&mut g, card, None);
    passes(&mut g);
    reject(&mut g, target(card));
    act(&mut g, target(targets[0]));
    finish_targets(&mut g);
    settle(&mut g);
    assert!(g.object_view(targets[0]).tapped);
    assert!(g.keywords(card).contains(Keywords::FLYING));
    let alarm = put(&mut g, P, "Raise the Alarm", Zone::Hand);
    cast(&mut g, alarm, None);
    passes(&mut g);
    for &recipient in &targets[1..] {
        if matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
        }
        act(&mut g, target(recipient));
        finish_targets(&mut g);
    }
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert!(targets.iter().all(|&id| g.object_view(id).tapped));
    let enemy = put(&mut g, Q, "Raise the Alarm", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, enemy, None);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.controlled_token_ids(Q).count(), 2);
}

#[test]
fn spirit_bonds_may_pay_once_per_nontoken_entry_then_sacrifice_a_spirit_for_another_creature() {
    let mut g = scenario(P);
    let bonds = play(&mut g, "Spirit Bonds");
    let creature = put(&mut g, P, "Bear Cub", Zone::Hand);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    cast(&mut g, creature, None);
    passes(&mut g);
    passes(&mut g);
    let mut skipped = g.clone();
    act(&mut skipped, Action::DeclineResolutionMana);
    settle(&mut skipped);
    assert_eq!(skipped.controlled_token_ids(P).count(), 0);
    reject(&mut skipped, activation(bonds, 0));
    act(
        &mut g,
        Action::PayResolutionMana {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 1);
    let token = g.controlled_token_ids(P).next().unwrap();
    let view = g.object_view(token);
    assert_eq!(stats(&g, token), (1, 1));
    assert!(view.has_subtype("Spirit") && view.keywords.contains(Keywords::FLYING));
    assert_eq!(view.colors, colors::WHITE);
    let other = put(&mut g, P, "Taurean Mauler", Zone::Battlefield);
    for sacrifice in [token, other] {
        let mut branch = g.clone();
        branch.state.players[P.index()].mana = [1, 0, 0, 0, 0, 1];
        act(&mut branch, activation(bonds, 0));
        for illegal in [token, other] {
            reject(&mut branch, target(illegal));
        }
        act(&mut branch, target(enemy));
        finish_targets(&mut branch);
        let object = branch.object_ref(creature);
        reject(&mut branch, Action::ChooseAdditionalCost { object });
        let object = branch.object_ref(sacrifice);
        act(&mut branch, Action::ChooseAdditionalCost { object });
        pay(&mut branch);
        assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        assert!(!branch.on_battlefield(sacrifice));
        assert!(!branch.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
        settle(&mut branch);
        assert!(branch.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
        branch.finish_cleanup();
        assert!(!branch.keywords(enemy).contains(Keywords::INDESTRUCTIBLE));
    }
}
