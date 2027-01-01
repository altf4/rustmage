//! M15 reprints where another set's tests compare only templates or miss a distinct choice.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn a_dying_black_cat_forces_a_seeded_random_discard_without_showing_the_rest() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Black Cat", Zone::Battlefield);
    let cards = ["Hill Giant", "Bear Cub", "Forest"].map(|name| put(&mut g, Q, name, Zone::Hand));
    let murder = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(cat)));
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    let before = g.snapshot();
    let mut expected_rng = g.state.rng;
    let chosen = cards[expected_rng.below(3) as usize];
    settle(&mut g);
    let mut replay = scenario(Q);
    replay.restore(&before).unwrap();
    settle(&mut replay);
    assert_eq!(g.snapshot(), replay.snapshot());
    assert_eq!(g.state.rng, expected_rng);
    assert_eq!(g.hand_count(Q), 2);
    assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
    let visible = g.observe(P);
    for card in cards {
        assert_eq!(visible.objects.iter().any(|o| o.id == card), card == chosen);
    }
}

#[test]
fn carrion_crow_is_a_tapped_flying_zombie_even_when_it_returns_from_a_graveyard() {
    let mut g = scenario(P);
    let crow = put(&mut g, P, "Carrion Crow", Zone::Hand);
    cast(&mut g, crow, None);
    settle(&mut g);
    assert!(g.object_view(crow).tapped);
    assert_eq!(stats(&g, crow), (2, 2));
    assert!(g.keywords(crow).contains(Keywords::FLYING));
    assert!(g.has_subtype(crow, "Zombie"));
    g.move_object(crow, Zone::Graveyard);
    let return_spell = put(&mut g, P, "Zombify", Zone::Hand);
    cast(&mut g, return_spell, Some(Target::Card(crow)));
    settle(&mut g);
    assert!(g.on_battlefield(crow));
    assert!(g.object_view(crow).tapped);
}

fn convoke(
    g: &mut Game,
    spell: CardId,
    targets: &[CardId],
    payer: CardId,
    contribution: ConvokeContribution,
) {
    act(g, Action::AnnounceCast { card: spell });
    for &id in targets {
        act(g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    act(g, Action::BeginConvoke);
    let object = g.object_ref(payer);
    act(
        g,
        Action::ChooseConvoker {
            object,
            contribution,
        },
    );
    pay(g);
    assert!(g.object_view(payer).tapped);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn black_convoke_pays_the_only_colored_pip_for_covenant_or_unmake() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Black Cat", Zone::Battlefield);
    let body = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let covenant = put(&mut g, P, "Covenant of Blood", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 6];
    convoke(&mut g, covenant, &[body], cat, ConvokeContribution::Black);
    let mut invalid = g.clone();
    invalid.move_object(body, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(invalid.state.players[P.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(body).damage, 4);
    assert_eq!(g.state.players[P.index()].life, 24);

    let mut g = scenario(P);
    let crow = put(&mut g, P, "Carrion Crow", Zone::Battlefield);
    let [a, b] = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    let unmake = put(&mut g, P, "Unmake the Graves", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 0, 0, 4];
    convoke(&mut g, unmake, &[a, b], crow, ConvokeContribution::Black);
    g.move_object(b, Zone::Exile);
    g.move_object(b, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
}

#[test]
fn crowds_favor_can_convoke_the_target_for_first_strike_through_cleanup() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let favor = put(&mut g, P, "Crowd's Favor", Zone::Hand);
    g.state.players[P.index()].mana = [0; 6];
    convoke(&mut g, favor, &[giant], giant, ConvokeContribution::Red);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (4, 3));
    assert!(g.keywords(giant).contains(Keywords::FIRST_STRIKE));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, giant), (3, 3));
    assert!(!g.keywords(giant).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn flesh_to_dust_bypasses_an_actual_regeneration_shield() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let glee = put(&mut g, P, "Butcher's Glee", Zone::Hand);
    cast(&mut g, glee, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(
        g.observe(Q).regeneration_shields[0].recipient,
        g.object_ref(bear)
    );
    for (name, expected) in [
        ("Murder", Zone::Battlefield),
        ("Flesh to Dust", Zone::Graveyard),
    ] {
        let mut branch = g.clone();
        let kill = put(&mut branch, P, name, Zone::Hand);
        cast(&mut branch, kill, Some(Target::Card(bear)));
        settle(&mut branch);
        assert_eq!(branch.object_view(bear).zone, expected, "{name}");
    }
}

#[test]
fn blastfire_bolt_destroys_every_equipment_on_the_damaged_creature_only() {
    let mut g = scenario(P);
    let damaged = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let [a, b, c] = [P, Q, Q].map(|owner| put(&mut g, owner, "Short Bow", Zone::Battlefield));
    for (gear, creature) in [(a, damaged), (b, damaged), (c, other)] {
        assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(creature)));
    }
    let aura = put(&mut g, P, "Pacifism", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(damaged)));
    settle(&mut g);
    let bolt = put(&mut g, P, "Blastfire Bolt", Zone::Hand);
    cast(&mut g, bolt, Some(Target::Card(damaged)));
    settle(&mut g);
    assert_eq!(g.object_view(damaged).damage, 5);
    for gear in [a, b] {
        assert_eq!(g.object_view(gear).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(c) && g.on_battlefield(aura));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(damaged)));
}

#[test]
fn clear_a_path_requires_defender_at_both_target_checks() {
    let mut g = scenario(P);
    let wall = put(&mut g, Q, "Wall of Wood", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Clear a Path", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(other));
    act(&mut g, target(wall));
    pay(&mut g);
    let mut blank = g.clone();
    blank.remove_abilities_exact(
        &[blank.object_ref(wall)],
        blank.object_ref(other),
        P,
        AnimationDuration::EndOfTurn,
    );
    settle(&mut blank);
    assert!(blank.on_battlefield(wall));
    settle(&mut g);
    assert_eq!(g.object_view(wall).zone, Zone::Graveyard);
}

#[test]
fn frenzied_goblin_targets_before_its_optional_payment_and_only_payment_stops_blocks() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Frenzied Goblin", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, target(blocker));
    passes(&mut g);
    let payment = [0, 0, 0, 1, 0, 0];
    for paid in [false, true] {
        let mut branch = g.clone();
        let decision = if paid {
            Action::PayResolutionMana { payment }
        } else {
            Action::DeclineResolutionMana
        };
        act(&mut branch, decision);
        settle(&mut branch);
        passes(&mut branch);
        let block = Action::Block { blocker, attacker };
        if paid {
            reject(&mut branch, block);
            act(
                &mut branch,
                Action::Block {
                    attacker,
                    blocker: other,
                },
            );
        } else {
            act(&mut branch, block);
        }
    }
}

#[test]
fn hoarding_dragon_links_just_the_selected_artifact_for_optional_recovery_on_death() {
    let mut g = scenario(P);
    let artifact = put(&mut g, P, "Mind Stone", Zone::Library);
    let unrelated = put(&mut g, P, "Short Bow", Zone::Exile);
    let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
    let dragon = put(&mut g, P, "Hoarding Dragon", Zone::Hand);
    cast(&mut g, dragon, None);
    passes(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(artifact).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: artifact });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Exile);
    let mut bounce = g.clone();
    let spell = put(&mut bounce, P, "Unsummon", Zone::Hand);
    cast(&mut bounce, spell, Some(Target::Card(dragon)));
    settle(&mut bounce);
    assert_eq!(bounce.object_view(artifact).zone, Zone::Exile);
    let murder = put(&mut g, P, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(dragon)));
    passes(&mut g);
    passes(&mut g);
    for accept in [false, true] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(
            branch.object_view(artifact).zone,
            if accept { Zone::Hand } else { Zone::Exile }
        );
        assert_eq!(branch.object_view(unrelated).zone, Zone::Exile);
    }
}

#[test]
fn starter_dragons_stack_red_pumps_without_losing_flying() {
    for (name, base) in [("Furnace Whelp", 2), ("Shivan Dragon", 5)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        let activate = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 0];
        for n in 1..=2 {
            act(&mut g, activate.clone());
            pay(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, card), (base + n, base));
            assert!(g.keywords(card).contains(Keywords::FLYING));
        }
        reject(&mut g, activate);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, card), (base, base));
        assert!(g.keywords(card).contains(Keywords::FLYING));
    }
}
