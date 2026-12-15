use crate::flows::{
    advance, announce_activation, apply_raw_and_index, checkpoint, choose_targets, resolve, tokens,
};
use crate::{cast_named, next_turn, passes, play, support::*};
use rustmage_core::{cards::*, engine::*};

const B2: ManaCost = ManaCost {
    generic: 2,
    colored: [0, 0, 1, 0, 0, 0],
};
const B3: ManaCost = ManaCost { generic: 3, ..B2 };
const B4: ManaCost = ManaCost { generic: 4, ..B2 };
const BB4: ManaCost = ManaCost {
    generic: 4,
    colored: [0, 0, 2, 0, 0, 0],
};
const R2: ManaCost = ManaCost {
    generic: 2,
    colored: [0, 0, 0, 1, 0, 0],
};
const R3: ManaCost = ManaCost { generic: 3, ..R2 };

fn announce_mutation(g: &mut Game, name: &str, host: CardId, cost: ManaCost) -> CardId {
    let p = g.actor().unwrap();
    let card = put(g, p, name, Zone::Hand);
    let action = Action::AnnounceMutate {
        card,
        face: CastFace::Normal,
        cost,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    };
    act(g, action);
    choose_targets(g, &[Target::Card(host)]);
    pay(g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.method, CastMethod::Mutate, "{name}");
    assert_eq!(
        receipt.payment.iter().sum::<u32>(),
        cost.colored.iter().sum::<u32>() + cost.generic,
        "{name}"
    );
    card
}

fn merge(g: &mut Game, name: &str, host: CardId, cost: ManaCost, on_top: bool) {
    let prior = g.object_ref(host);
    let card = announce_mutation(g, name, host, cost);
    passes(g);
    apply_raw_and_index(g, Action::ChooseMutationPlacement { on_top });
    assert_eq!(g.object_ref(host), prior);
    assert_eq!(g.object_view(card).zone, Zone::Outside);
}

#[test]
fn ordinary_casts_have_printed_size_and_keywords_without_mutation_rewards() {
    let p = Player::P0;
    for (name, size, keywords) in [
        ("Cavern Whisperer", (4, 4), Keywords::MENACE),
        ("Chittering Harvester", (4, 6), Keywords::NONE),
        ("Dirge Bat", (3, 3), Keywords::FLASH.union(Keywords::FLYING)),
        ("Insatiable Hemophage", (3, 3), Keywords::DEATHTOUCH),
        ("Cloudpiercer", (5, 4), Keywords::REACH),
        ("Everquill Phoenix", (4, 4), Keywords::FLYING),
        ("Porcuparrot", (3, 4), Keywords::NONE),
    ] {
        let mut g = scenario(p);
        let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let hand = put(&mut g, p.other(), "Shock", Zone::Hand);
        let body = play(&mut g, name, None);
        assert_eq!(stats(&g, body), size, "{name}");
        assert!(
            g.keywords(body).contains(Keywords::MUTATE.union(keywords)),
            "{name}"
        );
        assert_eq!(g.mutation_count(g.object_ref(body)), 0);
        assert_eq!(g.object_view(enemy).zone, Zone::Battlefield);
        assert_eq!(g.object_view(hand).zone, Zone::Hand);
        assert_eq!(g.state.players[0].life, 20);
        assert_eq!(g.state.players[1].life, 20);
        assert_eq!(g.controlled_token_ids(p).count(), 0);
    }
}

#[test]
fn whisperer_under_a_host_forces_discard_again_on_the_next_mutation() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let keep = put(&mut g, p.other(), "Forest", Zone::Hand);
    for (name, cost, on_top) in [("Cavern Whisperer", B3, false), ("Porcuparrot", R2, true)] {
        let discard = put(&mut g, p.other(), "Shock", Zone::Hand);
        merge(&mut g, name, host, cost, on_top);
        assert_eq!(stats(&g, host), if on_top { (3, 4) } else { (1, 5) });
        assert!(g.keywords(host).contains(Keywords::MENACE));
        let action = Action::Discard { card: discard };
        checkpoint(&mut g, action.clone());
        assert_eq!(g.actor(), Some(p.other()));
        assert!(
            g.observe(p)
                .objects
                .iter()
                .all(|o| o.id != keep && o.id != discard)
        );
        reject(&mut g, Action::Pass);
        apply_raw_and_index(&mut g, action);
        resolve(&mut g);
        assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(g.object_view(keep).zone, Zone::Hand);
    }
}

#[test]
fn harvester_makes_the_opponent_choose_even_a_hexproof_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut empty = g.clone();
    merge(&mut empty, "Chittering Harvester", host, B4, true);
    resolve(&mut empty);
    assert_eq!(stats(&empty, host), (4, 6));
    let first = put(&mut g, p.other(), "Frenzied Raptor", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    g.add_counter(second, CounterKind::Hexproof, 1);
    merge(&mut g, "Chittering Harvester", host, B4, true);
    let victim = g.object_ref(second);
    let sacrifice = |a: &Action| matches!(a,Action::Sacrifice{object}|Action::ChooseEffectObject{object} if *object==victim);
    advance(&mut g, |g| g.legal_actions().iter().any(sacrifice));
    assert_eq!(g.actor(), Some(p.other()));
    reject(&mut g, Action::FinishEffectChoice);
    choose(&mut g, sacrifice);
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    resolve(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Battlefield);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.object_view(host).zone, Zone::Battlefield);
}

#[test]
fn dirge_bat_flashes_in_and_only_a_successful_merge_destroys_an_enemy_creature_or_walker() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Gloom Pangolin", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    act(&mut g, Action::Pass);
    let mut ordinary = g.clone();
    let cast = play(&mut ordinary, "Dirge Bat", None);
    assert_eq!(ordinary.object_view(cast).zone, Zone::Battlefield);
    assert_eq!(ordinary.object_view(walker).zone, Zone::Battlefield);
    g.state.players[1].mana = [0, 0, 2, 0, 0, 4];
    let bat = announce_mutation(&mut g, "Dirge Bat", host, BB4);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    let mut stale = g.clone();
    stale.move_object(host, Zone::Exile);
    stale.move_object(host, Zone::Battlefield);
    resolve(&mut stale);
    assert_eq!(stale.object_view(bat).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(walker).zone, Zone::Battlefield);
    passes(&mut g);
    act(&mut g, Action::ChooseMutationPlacement { on_top: false });
    checkpoint(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    assert_eq!(g.actor(), Some(p));
    assert!(g.keywords(host).contains(Keywords::FLYING));
    for id in [host, land] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for (victim, other) in [(walker, creature), (creature, walker)] {
        let mut child = g.clone();
        choose_targets(&mut child, &[Target::Card(victim)]);
        resolve(&mut child);
        assert_eq!(child.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(child.object_view(other).zone, Zone::Battlefield);
    }
}

#[test]
fn cloudpiercer_uses_one_optional_private_discard_and_never_draws_without_it() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut empty = g.clone();
    merge(&mut empty, "Cloudpiercer", host, R3, true);
    passes(&mut empty);
    assert!(
        !empty
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::Discard { .. }))
    );
    act(&mut empty, Action::DeclineEffectPayment);
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);

    let card = put(&mut g, p, "Shock", Zone::Hand);
    let keep = put(&mut g, p, "Mountain", Zone::Hand);
    merge(&mut g, "Cloudpiercer", host, R3, false);
    assert!(g.keywords(host).contains(Keywords::REACH));
    passes(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(declined.object_view(card).zone, Zone::Hand);
    assert!(
        g.observe(p.other())
            .objects
            .iter()
            .all(|o| o.id != card && o.id != keep)
    );
    apply_raw_and_index(&mut g, Action::Discard { card });
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(keep).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn mamba_targeting_rechecks_control_and_applies_a_separate_penalty_on_each_merge() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Lava Serpent", Zone::Battlefield);
    let friend = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let host = play(&mut g, "Zagoth Mamba", None);
    assert_eq!(stats(&g, host), (1, 1));
    assert_eq!(stats(&g, enemy), (5, 5));
    for (on_top, size) in [(true, (3, 3)), (false, (1, 1))] {
        merge(&mut g, "Porcuparrot", host, R2, on_top);
        checkpoint(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(friend),
            },
        );
        choose_targets(&mut g, &[Target::Card(enemy)]);
        if on_top {
            let mut changed = g.clone();
            changed.change_controller(changed.object_ref(enemy), p);
            resolve(&mut changed);
            assert_eq!(stats(&changed, enemy), (5, 5));
        }
        resolve(&mut g);
        assert_eq!(stats(&g, enemy), size);
    }
    next_turn(&mut g);
    assert_eq!(stats(&g, enemy), (5, 5));
}

#[test]
fn each_phoenix_mutation_creates_a_separate_feather_that_can_reanimate_a_phoenix() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Frenzied Raptor", Zone::Battlefield);
    let token = Card::from_catalogue_id(10088);
    merge(&mut g, "Everquill Phoenix", host, R3, false);
    resolve(&mut g);
    assert_eq!(tokens(&g, p, token).len(), 1);
    merge(&mut g, "Porcuparrot", host, R2, true);
    resolve(&mut g);
    assert!(g.keywords(host).contains(Keywords::FLYING));
    let feathers = tokens(&g, p, token);
    assert_eq!(feathers.len(), 2);
    assert_eq!(g.object_view(feathers[0]).colors, 8);
    assert_eq!(g.object_view(feathers[0]).kinds, 16);
    let phoenix = put(&mut g, p, "Everquill Phoenix", Zone::Graveyard);
    let invalid = put(&mut g, p, "Porcuparrot", Zone::Graveyard);
    announce_activation(&mut g, feathers[0], 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(invalid),
        },
    );
    choose_targets(&mut g, &[Target::Card(phoenix)]);
    pay(&mut g);
    assert_eq!(tokens(&g, p, token), [feathers[1]]);
    resolve(&mut g);
    assert_eq!(g.object_view(phoenix).zone, Zone::Battlefield);
    assert!(g.object_view(phoenix).tapped);
    assert_eq!(tokens(&g, p, token), [feathers[1]]);
}

fn fire_inherited(g: &mut Game, host: CardId, target: Target) {
    choose(
        g,
        |a| matches!(a,Action::AnnounceInheritedAbility{source,..} if source.card==host),
    );
    choose_targets(g, &[target]);
    pay(g);
    assert!(g.object_view(host).tapped);
}

#[test]
fn porcuparrot_taps_for_zero_or_for_the_mutations_of_its_host() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ordinary = put(&mut g, p, "Porcuparrot", Zone::Battlefield);
    announce_activation(&mut g, ordinary, 0);
    choose_targets(&mut g, &[Target::Player(p.other())]);
    pay(&mut g);
    resolve(&mut g);
    assert!(g.object_view(ordinary).tapped);
    assert_eq!(g.state.players[0].life, 20);
    let host = put(&mut g, p, "Gloom Pangolin", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    merge(&mut g, "Porcuparrot", host, R2, false);
    resolve(&mut g);
    fire_inherited(&mut g, host, Target::Card(victim));
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 1);
    assert_eq!(stats(&g, host), (1, 5));
}

#[test]
fn hemophage_and_porcuparrot_keep_the_last_mutation_count_through_departure() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    merge(&mut g, "Insatiable Hemophage", host, B2, true);
    resolve(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (21, 19));
    assert!(g.keywords(host).contains(Keywords::DEATHTOUCH));
    merge(&mut g, "Porcuparrot", host, R2, false);
    assert_eq!(g.mutation_count(g.object_ref(host)), 2);
    assert_eq!(g.state.stack.len(), 1);
    fire_inherited(&mut g, host, Target::Player(p.other()));
    let mut live = g.clone();
    settle(&mut live);
    assert_eq!(
        (live.state.players[0].life, live.state.players[1].life),
        (23, 15)
    );
    cast_named(&mut g, "Murder", Some(Target::Card(host)));
    passes(&mut g);
    for remaining in [3, 2] {
        let order = g.observe(p).merge_ordering_choice.unwrap();
        assert_eq!(order.components.len(), remaining);
        assert!(g.observe(p.other()).merge_ordering_choice.is_none());
        apply_raw_and_index(
            &mut g,
            Action::ChooseMergeOrder {
                first: order.components[0],
            },
        );
    }
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (23, 15));
}
