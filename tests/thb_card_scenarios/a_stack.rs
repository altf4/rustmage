//! Opposing turns, linked exile, spell copies and aggregate stack payments.
use super::a_constellation::{soldiers, target};
use super::a_creatures::{activation, cleanup, passes};
use super::a_grave::play;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn priority(g: &mut Game, p: Player) {
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(p));
}

fn disenchant(g: &mut Game, p: Player, lock: CardId) {
    let answer = put(g, p, "Disenchant", Zone::Hand);
    cast(g, answer, Some(Target::Card(lock)));
    passes(g);
    assert_eq!(g.object_view(lock).zone, Zone::Graveyard);
}

#[test]
fn erasure_exiles_an_uncounterable_spell_and_bars_only_opponents_until_departure() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Hullbreaker Horror", Zone::Hand);
    let same = put(&mut g, p, "Hullbreaker Horror", Zone::Hand);
    let free = put(&mut g, q, "Hullbreaker Horror", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    let lock = play(&mut g, q, "Ashiok's Erasure");
    aim(&mut g, Target::Spell(spell));
    let mut early = g.clone();
    disenchant(&mut early, p, lock);
    passes(&mut early);
    assert_eq!(early.object_view(spell).zone, Zone::Stack);
    settle(&mut early);
    assert_eq!(early.object_view(spell).zone, Zone::Exile);
    cast(&mut early, same, None);
    settle(&mut early);
    assert!(early.on_battlefield(same));

    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    reject(&mut g, Action::AnnounceCast { card: same });
    assert!(!g.legal_actions().iter().any(
        |action| matches!(action,Action::Cast{card,..}|Action::AnnounceCast{card} if *card==same)
    ));
    let mut own = g.clone();
    act(&mut own, Action::Pass);
    cast(&mut own, free, None);
    settle(&mut own);
    assert!(own.on_battlefield(free));
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Exile);
    cast(&mut stale, same, None);
    settle(&mut stale);
    assert!(stale.on_battlefield(same));

    disenchant(&mut g, p, lock);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.state.stack.len(), 1);
    cast(&mut g, same, None);
    passes(&mut g);
    assert!(g.on_battlefield(same));
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
    assert_eq!(g.hand_count(p), 1);
}

fn copied_divination(g: &mut Game, p: Player) -> (CardId, u64) {
    play(g, p, "Galvanic Iteration");
    let spell = put(g, p, "Divination", Zone::Hand);
    cast(g, spell, None);
    passes(g);
    assert_eq!(g.state.stack.len(), 2);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    (spell, copy.id)
}

#[test]
fn exiling_a_copy_removes_it_but_does_not_link_a_card_or_a_name() {
    let p = Player::P0;
    let mut g = scenario(p);
    let (spell, copy) = copied_divination(&mut g, p);
    act(&mut g, Action::Pass);
    let lock = play(&mut g, p.other(), "Ashiok's Erasure");
    aim(&mut g, Target::Stack(copy));
    passes(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    play(&mut g, p, "Divination");
    assert_eq!(g.hand_count(p), 4);
    disenchant(&mut g, p, lock);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 4);
}

#[test]
fn denial_accepts_no_targets_and_can_save_just_a_copy() {
    let p = Player::P0;
    let mut empty = scenario(p);
    let spent = play(&mut empty, p, "Whirlwind Denial");
    assert_eq!(empty.object_view(spent).zone, Zone::Graveyard);
    let mut g = scenario(p);
    let (original, copy) = copied_divination(&mut g, p);
    let base = g.state.stack[0].id;
    act(&mut g, Action::Pass);
    let denial = put(&mut g, p.other(), "Whirlwind Denial", Zone::Hand);
    cast(&mut g, denial, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    passes(&mut g);
    branch(&mut g, Action::SelectStackPayment { id: copy });
    reject(&mut g, Action::SelectStackPayment { id: base });
    branch(&mut g, Action::ConfirmStackPayments);
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 4],
        },
    );
    assert_eq!(g.object_view(original).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].id, copy);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn denial_prices_each_opposing_spell_trigger_or_activation_and_keeps_survivors_in_order() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let steed = put(&mut g, p, "Sunmane Pegasus", Zone::Battlefield);
    play(&mut g, p, "Omen of the Sun");
    let trigger = g.state.stack.last().unwrap().id;
    act(&mut g, activation(steed, 0));
    pay(&mut g);
    let activated = g.state.stack.last().unwrap().id;
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(q)));
    let hit = g.state.stack.last().unwrap().id;
    let horror = put(&mut g, p, "Hullbreaker Horror", Zone::Hand);
    cast(&mut g, horror, None);
    let uncounterable = g.state.stack.last().unwrap().id;
    act(&mut g, Action::Pass);
    let answer = put(&mut g, q, "Shock", Zone::Hand);
    cast(&mut g, answer, Some(Target::Player(p)));
    let friendly = g.state.stack.last().unwrap().id;
    let denial = put(&mut g, q, "Whirlwind Denial", Zone::Hand);
    cast(&mut g, denial, None);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 7, 0];
    g.add_quality_mana(
        p,
        [0, 0, 0, 0, 0, 8],
        Some(mana_lots::Quality {
            restriction: mana_lots::ManaRestrictionView::ArtifactSpell,
            ..mana_lots::Quality::ORDINARY
        }),
    );
    passes(&mut g);
    assert_eq!(g.actor(), Some(p));
    let ids = |g: &Game| g.state.stack.iter().map(|item| item.id).collect::<Vec<_>>();
    let select = |id| Action::SelectStackPayment { id };
    let mut none = g.clone();
    branch(&mut none, Action::DeclineResolutionMana);
    assert_eq!(ids(&none), [uncounterable, friendly]);
    settle(&mut none);
    soldiers(&none, p, 0);
    assert_eq!(none.state.players[p.index()].life, STARTING_LIFE - 2);
    assert_eq!(none.state.players[q.index()].life, STARTING_LIFE);
    assert!(none.on_battlefield(horror));

    reject(&mut g, select(friendly));
    branch(&mut g, select(hit));
    reject(&mut g, select(hit));
    branch(&mut g, select(trigger));
    reject(&mut g, select(activated));
    for viewer in [p, q] {
        let request = g.observe(viewer).resolution_payment.unwrap();
        assert_eq!(request.cost.generic, 8);
        assert_eq!(request.stack_payment.unwrap().selected, [hit, trigger]);
    }
    branch(&mut g, Action::ConfirmStackPayments);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 8],
        },
    );
    branch(&mut g, Action::TapMana { card: land });
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 8, 0],
        },
    );
    assert_eq!(ids(&g), [trigger, hit, uncounterable, friendly]);
    settle(&mut g);
    soldiers(&g, p, 2);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
    assert_eq!(g.state.players[q.index()].life, STARTING_LIFE - 2);
    assert!(!g.keywords(steed).contains(Keywords::LIFELINK));
}

fn flash(g: &mut Game, p: Player) -> CardId {
    priority(g, p);
    let spell = put(g, p, "Riptide Turtle", Zone::Hand);
    cast(g, spell, None);
    spell
}

#[test]
fn lionfish_targets_a_nonland_on_the_first_off_turn_spell_and_can_decline() {
    let p = Player::P0;
    let mut root = scenario(p);
    let fish = play(&mut root, p, "Stinging Lionfish");
    let enchant = put(&mut root, p.other(), "Glorious Anthem", Zone::Battlefield);
    let land = put(&mut root, p.other(), "Island", Zone::Battlefield);
    flash(&mut root, p);
    settle(&mut root);
    cleanup(&mut root);
    root.state.players[p.index()].mana = [8; 6];
    for (victim, initial) in [(enchant, false), (fish, true)] {
        let mut g = root.clone();
        if initial {
            g.tap_objects(&[victim]);
        }
        flash(&mut g, p);
        reject(&mut g, target(land));
        reject(&mut g, Action::FinishTargets);
        aim(&mut g, Target::Card(victim));
        passes(&mut g);
        for accept in [false, true] {
            let mut child = g.clone();
            branch(&mut child, Action::ChooseOptional { accept });
            settle(&mut child);
            assert_eq!(child.object_view(victim).tapped, initial ^ accept);
            flash(&mut child, p);
            assert_eq!(child.state.stack.len(), 1);
            settle(&mut child);
        }
    }
}

#[test]
fn hippocamp_rewards_the_cast_before_resolution_and_both_observers_see_earlier_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    play(&mut g, p, "Wavebreak Hippocamp");
    flash(&mut g, p);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    cleanup(&mut g);
    for state in &mut g.state.players {
        state.mana = [8; 6];
    }
    let turtle = flash(&mut g, p);
    assert_eq!(g.state.stack.len(), 2);
    priority(&mut g, p.other());
    let counter = put(&mut g, p.other(), "Counterspell", Zone::Hand);
    cast(&mut g, counter, Some(Target::Spell(turtle)));
    settle(&mut g);
    assert_eq!(g.object_view(turtle).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 1);
    flash(&mut g, p);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);

    let mut late = scenario(p.other());
    flash(&mut late, p);
    settle(&mut late);
    for name in ["Stinging Lionfish", "Wavebreak Hippocamp"] {
        put(&mut late, p, name, Zone::Battlefield);
    }
    flash(&mut late, p);
    assert_eq!(late.state.stack.len(), 1);
    settle(&mut late);
    assert_eq!(late.hand_count(p), 0);
}
