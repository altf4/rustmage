use super::*;

const ONE: Mana = [0, 0, 0, 0, 0, 1];
const TWO: Mana = [0, 0, 0, 0, 0, 2];

#[test]
fn fixed_cycling_discards_for_the_printed_cost_before_one_private_draw_for_either_seat() {
    for (name, ability, payment) in [
        ("Coordinated Charge", 0, TWO),
        ("Drannith Healer", 0, ONE),
        ("Flourishing Fox", 0, ONE),
        ("Imposing Vantasaur", 0, ONE),
        ("Splendor Mare", 0, [1, 0, 0, 0, 0, 1]),
        ("Valiant Rescuer", 0, TWO),
        ("Will of the All-Hunter", 0, TWO),
        ("Avian Oddity", 0, [0, 1, 0, 0, 0, 2]),
        ("Boon of the Wish-Giver", 0, ONE),
        ("Frostveil Ambush", 0, ONE),
        ("Hampering Snare", 0, TWO),
        ("Neutralize", 0, TWO),
        ("Ominous Seas", 1, TWO),
        ("Reconnaissance Mission", 0, TWO),
        ("Startling Development", 0, ONE),
    ] {
        for p in [Player::P0, Player::P1] {
            let mut g = scenario(p);
            let id = hand(&mut g, p, name);
            let top = put(&mut g, p, "Island", Zone::Library);
            let action = Action::AnnounceActivate {
                card: id,
                ability,
                counter_payment: Counters::default(),
            };
            let mut short = payment;
            short[5] -= 1;
            g.state.players[p.index()].mana = short;
            reject(&mut g, action.clone());
            if payment[0] + payment[1] > 0 {
                let mut wrong = payment;
                wrong[5] += 1;
                wrong[0] = 0;
                wrong[1] = 0;
                g.state.players[p.index()].mana = wrong;
                reject(&mut g, action.clone());
            }
            g.state.players[p.index()].mana = payment;
            act(&mut g, action);
            pay(&mut g);
            assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
            assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
            assert_eq!(g.object_view(top).zone, Zone::Library, "{name}");
            assert_eq!(g.hand_count(p), 0);
            settle(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Hand);
            assert!(g.observe(p).objects.iter().any(|object| object.id == top));
            assert!(
                !g.observe(p.other())
                    .objects
                    .iter()
                    .any(|object| object.id == top)
            );
            assert_eq!(g.hand_count(p), 1);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
            assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 0);
            assert_eq!(g.observe(p.other()).cycling_history[0].name, name);
        }
    }
}

#[test]
fn healer_and_fox_observe_only_our_own_cycles_and_use_distinct_personal_triggers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let healer = deploy(&mut g, "Drannith Healer", [1, 0, 0, 0, 0, 1]);
    let fox = deploy(&mut g, "Flourishing Fox", [1, 0, 0, 0, 0, 0]);
    assert_eq!(stats(&g, healer), (2, 2));
    assert_eq!(stats(&g, fox), (1, 1));
    let discarded = hand(&mut g, p, "Drannith Healer");
    g.discard_batch(&[discarded], None);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let opposing = hand(&mut g, p.other(), "Flourishing Fox");
    act(&mut g, Action::Pass);
    cycle(&mut g, opposing, ONE);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
    assert_eq!(stats(&g, fox), (1, 1));
    for (n, name) in [(1, "Drannith Healer"), (2, "Flourishing Fox")] {
        let source = hand(&mut g, p, name);
        cycle(&mut g, source, ONE);
        order_triggers(&mut g);
        assert_eq!(g.state.stack.len(), 3);
        let mut stale = g.clone();
        stale.move_object(fox, Zone::Exile);
        stale.move_object(fox, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, fox), (1, 1));
        pass_pair(&mut g);
        pass_pair(&mut g);
        assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + n);
        assert_eq!(g.counter_count(fox, CounterKind::PlusOne), n as u64);
        assert_eq!(g.hand_count(p), n as usize - 1);
        settle(&mut g);
        assert_eq!(g.hand_count(p), n as usize);
    }
    assert_eq!(stats(&g, fox), (3, 3));
}

#[test]
fn rescuer_uses_the_players_first_cycle_even_before_entry_and_resets_on_the_opposing_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let cycled = hand(&mut g, p, "Boon of the Wish-Giver");
    let mut late = g.clone();
    cycle(&mut late, cycled, ONE);
    settle(&mut late);
    deploy(&mut late, "Valiant Rescuer", [1, 0, 0, 0, 0, 1]);
    late.move_object(cycled, Zone::Hand);
    cycle(&mut late, cycled, ONE);
    assert_eq!(late.state.stack.len(), 1);

    let rescuer = deploy(&mut g, "Valiant Rescuer", [1, 0, 0, 0, 0, 1]);
    assert_eq!(stats(&g, rescuer), (3, 1));
    let count = g.state.objects.len();
    cycle(&mut g, cycled, ONE);
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    assert_eq!(g.hand_count(p), 0);
    let token = g.object_view(count as CardId);
    assert!(token.is_token() && token.has_subtype("Human") && token.has_subtype("Soldier"));
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1));
    settle(&mut g);
    g.move_object(cycled, Zone::Hand);
    cycle(&mut g, cycled, ONE);
    settle(&mut g);
    assert_eq!(g.state.objects.len(), count + 1);
    next_main(&mut g);
    act(&mut g, Action::Pass);
    g.move_object(cycled, Zone::Hand);
    cycle(&mut g, cycled, ONE);
    settle(&mut g);
    assert_eq!(g.state.objects.len(), count + 2);
}

#[test]
fn tactician_requires_an_opposing_creature_and_taps_it_before_the_draw() {
    let p = Player::P0;
    let mut g = scenario(p);
    let tactician = deploy(&mut g, "Snare Tactician", [1, 0, 0, 0, 0, 2]);
    assert_eq!(stats(&g, tactician), (2, 3));
    let id = hand(&mut g, p, "Coordinated Charge");
    let mut empty = g.clone();
    cycle(&mut empty, id, TWO);
    settle(&mut empty);
    assert_eq!(empty.hand_count(p), 1);
    let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    cycle(&mut g, id, TWO);
    reject(&mut g, target(tactician));
    g = branch(g, target(opposing));
    complete(&mut g);
    pass_pair(&mut g);
    assert!(g.object_view(opposing).tapped);
    assert_eq!(g.hand_count(p), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn the_mare_and_oddity_share_their_printed_ability_with_a_friendly_creature_when_cycled() {
    let p = Player::P1;
    for (name, mana, cycling, body, keyword, kind) in [
        (
            "Splendor Mare",
            [1, 0, 0, 0, 0, 2],
            [1, 0, 0, 0, 0, 1],
            (3, 3),
            Keywords::LIFELINK,
            CounterKind::Lifelink,
        ),
        (
            "Avian Oddity",
            [0, 1, 0, 0, 0, 3],
            [0, 1, 0, 0, 0, 2],
            (2, 4),
            Keywords::FLYING,
            CounterKind::Flying,
        ),
    ] {
        let mut cast_game = scenario(p);
        let body_id = deploy(&mut cast_game, name, mana);
        assert_eq!(stats(&cast_game, body_id), body);
        assert!(cast_game.keywords(body_id).contains(keyword));
        assert_eq!(cast_game.counter_count(body_id, kind), 0);
        cast_game.state.objects[body_id as usize].summoning_sick = false;
        declare(&mut cast_game, &[body_id]);
        advance(&mut cast_game, |g| g.state.step == Step::Main2);
        assert_eq!(
            cast_game.state.players[p.index()].life,
            STARTING_LIFE + if kind == CounterKind::Lifelink { 3 } else { 0 }
        );

        let mut g = scenario(p);
        let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let source = hand(&mut g, p, name);
        cycle(&mut g, source, cycling);
        reject(&mut g, target(enemy));
        act(&mut g, target(ally));
        complete(&mut g);
        let mut stale = g.clone();
        stale.move_object(ally, Zone::Exile);
        stale.move_object(ally, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stale.counter_count(ally, kind), 0);
        assert_eq!(stale.hand_count(p), 1);
        pass_pair(&mut g);
        assert_eq!(g.counter_count(ally, kind), 1);
        assert_eq!(g.hand_count(p), 0);
        settle(&mut g);
        assert_eq!(g.hand_count(p), 1);
        next_main(&mut g);
        assert!(g.keywords(ally).contains(keyword));
    }
}

#[test]
fn charge_and_snare_fix_the_affected_creatures_at_resolution() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dinosaur = deploy(&mut g, "Imposing Vantasaur", [1, 0, 0, 0, 0, 5]);
    assert_eq!(stats(&g, dinosaur), (3, 6));
    g.state.objects[dinosaur as usize].summoning_sick = false;
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let charge = hand(&mut g, p, "Coordinated Charge");
    let snare = hand(&mut g, p, "Hampering Snare");
    declare(&mut g, &[dinosaur]);
    assert!(!g.object_view(dinosaur).tapped);
    g.state.players[p.index()].mana = [1, 1, 0, 0, 0, 5];
    cast(&mut g, charge, None);
    settle(&mut g);
    assert_eq!(stats(&g, foe), (3, 3));
    assert_eq!(stats(&g, dinosaur), (5, 7));
    cast(&mut g, snare, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, ally), (4, 3));
    assert_eq!(stats(&g, foe), (1, 3));
    g.change_controller(g.object_ref(foe), p);
    g.change_controller(g.object_ref(ally), p.other());
    assert_eq!(stats(&g, ally), (4, 3));
    assert_eq!(stats(&g, foe), (1, 3));
    for owner in [p, p.other()] {
        let late = put(&mut g, owner, "Bear Cub", Zone::Battlefield);
        assert_eq!(stats(&g, late), (2, 2));
    }
    next_main(&mut g);
    assert_eq!(stats(&g, dinosaur), (3, 6));
    assert_eq!(stats(&g, ally), (2, 2));
    assert_eq!(stats(&g, foe), (3, 3));
}

#[test]
fn will_checks_blocking_at_resolution_and_only_that_mode_leaves_counters() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = hand(&mut g, p, "Will of the All-Hunter");
    declare(&mut g, &[attacker]);
    pass_pair(&mut g);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    cast(&mut g, spell, Some(Target::Card(blocker)));
    let mut removed = g.clone();
    removed.remove_from_combat(blocker, removed.object_ref(blocker));
    for (game, count) in [(&mut g, 2), (&mut removed, 0)] {
        settle(game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(stats(game, blocker), (4, 4));
        assert_eq!(game.counter_count(blocker, CounterKind::PlusOne), count);
        next_main(game);
        assert_eq!(
            stats(game, blocker),
            if count == 0 { (2, 2) } else { (4, 4) }
        );
    }
}

#[test]
fn frostveil_allows_zero_one_or_two_targets_and_tracks_their_untaps_separately() {
    let p = Player::P0;
    for count in 0..=2 {
        let mut g = scenario(p);
        let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let b = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = hand(&mut g, p, "Frostveil Ambush");
        g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 3];
        announce(&mut g, spell, &[Target::Card(a), Target::Card(b)][..count]);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if count == 2 {
            let mut partial = g.clone();
            partial.move_object(a, Zone::Exile);
            partial.move_object(a, Zone::Battlefield);
            settle(&mut partial);
            assert!(!partial.object_view(a).tapped);
            assert!(partial.object_view(b).tapped);
        }
        settle(&mut g);
        assert_eq!(g.object_view(a).tapped, count >= 1);
        assert_eq!(g.object_view(b).tapped, count == 2);
        next_main(&mut g);
        assert_eq!(g.object_view(b).tapped, count == 2);
        next_main(&mut g);
        assert_eq!(g.object_view(a).tapped, count >= 1);
        next_main(&mut g);
        assert!(!g.object_view(b).tapped);
        next_main(&mut g);
        assert!(!g.object_view(a).tapped);
    }
}

#[test]
fn neutralize_counters_any_spell_but_cannot_pick_an_activated_ability() {
    let p = Player::P1;
    for name in ["Bear Cub", "Divination"] {
        let mut g = scenario(p.other());
        let spell = put(&mut g, p.other(), name, Zone::Hand);
        let answer = hand(&mut g, p, "Neutralize");
        let bell = field(&mut g, p.other(), "Glimmerbell");
        act(&mut g, activate(bell));
        complete(&mut g);
        act(&mut g, Action::Pass);
        reject(&mut g, Action::AnnounceCast { card: answer });
        settle(&mut g);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 1];
        cast(&mut g, answer, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(g.object_view(answer).zone, Zone::Graveyard);
        assert_eq!(g.hand_count(p.other()), 0);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn development_preserves_noncreature_types_abilities_and_counters_until_cleanup() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dog = put(&mut g, p.other(), "Goldhound", Zone::Battlefield);
    g.add_counter(dog, CounterKind::PlusOne, 1);
    let spell = hand(&mut g, p, "Startling Development");
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, spell, Some(Target::Card(dog)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let form = g.object_view(dog);
    assert_eq!(
        (form.kinds, form.colors, form.power, form.toughness),
        (17, 2, 5, 5)
    );
    assert!(form.has_subtype("Treasure") && form.has_subtype("Serpent"));
    assert!(!form.has_subtype("Dog"));
    assert!(
        form.keywords
            .contains(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    );
    next_main(&mut g);
    let normal = g.object_view(dog);
    assert!(normal.has_subtype("Dog") && !normal.has_subtype("Serpent"));
    assert_eq!((normal.colors, normal.power, normal.toughness), (8, 2, 2));
}

#[test]
fn boon_draws_four_and_each_ominous_seas_payment_spends_exactly_eight_real_counters() {
    let p = Player::P0;
    let mut g = scenario(p);
    let seas = deploy(&mut g, "Ominous Seas", [0, 1, 0, 0, 0, 1]);
    g.draw_many(p.other(), 1);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let boon = hand(&mut g, p, "Boon of the Wish-Giver");
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 4];
    cast(&mut g, boon, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.hand_count(p), 4);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 4);
    settle(&mut g);
    assert_eq!(g.counter_count(seas, CounterKind::Foreshadow), 4);
    g.add_counter(seas, CounterKind::Foreshadow, 3);
    g.add_counter(seas, CounterKind::PlusOne, 1);
    let release = Action::AnnounceActivate {
        card: seas,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Foreshadow, 8),
    };
    reject(&mut g, release.clone());
    for extra in [0, 1] {
        let mut paid = g.clone();
        paid.draw_many(p, 1 + extra);
        paid.prepare_triggers();
        order_triggers(&mut paid);
        settle(&mut paid);
        let token = paid.state.objects.len() as CardId;
        act(&mut paid, release.clone());
        complete(&mut paid);
        assert_eq!(
            paid.counter_count(seas, CounterKind::Foreshadow),
            extra as u64
        );
        assert_eq!(paid.counter_count(seas, CounterKind::PlusOne), 1);
        assert_eq!(paid.state.objects.len(), token as usize);
        settle(&mut paid);
        assert_eq!(paid.state.objects.len(), token as usize + 1);
        let kraken = paid.object_view(token);
        assert!(kraken.is_token() && kraken.has_subtype("Kraken") && !kraken.tapped);
        assert_eq!(
            (
                kraken.power,
                kraken.toughness,
                kraken.colors,
                kraken.controller
            ),
            (8, 8, 2, p)
        );
        assert_eq!(kraken.keywords, Keywords::NONE);
        reject(&mut paid, release.clone());
    }
}

#[test]
fn mission_offers_one_draw_per_friendly_combat_dealer_to_a_player() {
    let p = Player::P1;
    let mut g = scenario(p);
    deploy(&mut g, "Reconnaissance Mission", [0, 2, 0, 0, 0, 2]);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "The Eternal Wanderer", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let packets = [
        (a, Target::Player(p.other()), false),
        (b, Target::Card(walker), true),
        (foreign, Target::Player(p), true),
    ]
    .map(|(source, target, combat)| DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable: true,
    });
    g.apply_damage_batch(&packets);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.move_object(walker, Zone::Graveyard);
    declare(&mut g, &[a, b]);
    advance(&mut g, |game| game.state.step == Step::CombatDamage);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.hand_count(p), 0);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.hand_count(p.other()), 0);
}

fn sharks(g: &Game) -> Vec<CardId> {
    (0..g.state.objects.len() as CardId)
        .filter(|&id| {
            let view = g.object_view(id);
            view.zone == Zone::Battlefield && view.is_token() && view.has_subtype("Shark")
        })
        .collect()
}

fn assert_shark(g: &Game, p: Player, size: i128) {
    let ids = sharks(g);
    assert_eq!(ids.len(), 1);
    let view = g.object_view(ids[0]);
    assert_eq!(
        (view.colors, view.controller, view.power, view.toughness),
        (2, p, size, size)
    );
    assert!(view.keywords.contains(Keywords::FLYING));
}

#[test]
fn cycling_typhoon_creates_a_shark_before_drawing_and_zero_size_dies() {
    let p = Player::P1;
    for x in [0, 3] {
        let mut g = scenario(p);
        let source = hand(&mut g, p, "Shark Typhoon");
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1 + x];
        act(&mut g, activate(source));
        reject(&mut g, Action::ChooseX { value: x + 1 });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 2);
        let mut anthem = g.clone();
        put(&mut anthem, p, "Glorious Anthem", Zone::Battlefield);
        pass_pair(&mut anthem);
        assert_shark(&anthem, p, i128::from(x) + 1);
        pass_pair(&mut g);
        assert_eq!(g.hand_count(p), 0);
        if x == 0 {
            assert!(sharks(&g).is_empty());
        } else {
            assert_shark(&g, p, i128::from(x));
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn typhoon_uses_cast_mana_value_including_x_even_after_countering_and_ignores_copies() {
    let p = Player::P0;
    let mut g = scenario(p);
    deploy(&mut g, "Shark Typhoon", [0, 1, 0, 0, 0, 5]);
    deploy(&mut g, "Bear Cub", [0, 0, 0, 0, 1, 1]);
    assert!(sharks(&g).is_empty());
    let scrutiny = put(&mut g, p, "Silver Scrutiny", Zone::Hand);
    let negate = put(&mut g, p.other(), "Negate", Zone::Hand);
    for copied in [false, true] {
        let mut trial = g.clone();
        if copied {
            put(&mut trial, p, "Double Vision", Zone::Battlefield);
        }
        trial.state.players[p.index()].mana = [0, 2, 0, 0, 0, 3];
        act(&mut trial, Action::AnnounceCast { card: scrutiny });
        act(&mut trial, Action::ChooseX { value: 3 });
        pay(&mut trial);
        order_triggers(&mut trial);
        if !copied {
            act(&mut trial, Action::Pass);
            cast(&mut trial, negate, Some(Target::Spell(scrutiny)));
            pass_pair(&mut trial);
            assert_eq!(trial.object_view(scrutiny).zone, Zone::Graveyard);
            assert!(sharks(&trial).is_empty());
        }
        settle(&mut trial);
        assert_shark(&trial, p, 5);
        assert_eq!(trial.hand_count(p), if copied { 6 } else { 0 });
    }
}
