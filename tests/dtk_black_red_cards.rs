//! Actual black and red Dragons of Tarkir cards through public actions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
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
    pay(game);
}

fn pass_until(game: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("timed out advancing turn");
}

fn dash(game: &Game, card: CardId) -> Action {
    Action::AnnounceDash {
        object: game.object_ref(card),
        face: CastFace::Normal,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    }
}

#[test]
fn actual_dash_cards_pay_their_printed_price_and_return_with_owned_haste() {
    for (name, mana, colored, keywords) in [
        (
            "Kolaghan Forerunners",
            3,
            ChoiceColor::Red,
            Keywords::TRAMPLE,
        ),
        ("Kolaghan Skirmisher", 3, ChoiceColor::Black, Keywords::NONE),
        ("Lightning Berserker", 1, ChoiceColor::Red, Keywords::NONE),
        ("Pitiless Horde", 4, ChoiceColor::Black, Keywords::NONE),
        (
            "Reckless Imp",
            2,
            ChoiceColor::Black,
            Keywords::FLYING.union(Keywords::CANT_BLOCK),
        ),
        ("Screamreach Brawler", 2, ChoiceColor::Red, Keywords::NONE),
        ("Sprinting Warbrute", 4, ChoiceColor::Red, Keywords::NONE),
        ("Warbringer", 3, ChoiceColor::Red, Keywords::NONE),
        ("Zurgo Bellstriker", 2, ChoiceColor::Red, Keywords::NONE),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let mut ordinary = game.clone();
        cast(&mut ordinary, card, None);
        settle(&mut ordinary);
        assert!(!ordinary.keywords(card).contains(Keywords::HASTE), "{name}");
        assert!(ordinary.observe(P).delayed_returns.is_empty(), "{name}");

        let action = dash(&game, card);
        act(&mut game, action);
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(receipt.method, CastMethod::Dash, "{name}");
        assert_eq!(receipt.payment.iter().sum::<u32>(), mana, "{name}");
        assert!(receipt.payment[colored.index()] >= if name == "Pitiless Horde" { 2 } else { 1 });
        settle(&mut game);
        let exact = game.object_ref(card);
        assert!(
            game.keywords(card)
                .contains(Keywords::HASTE.union(keywords)),
            "{name}"
        );
        assert_eq!(game.observe(P).delayed_returns[0].returning.object, exact);

        pass_until(&mut game, |game| game.state.pending == Pending::Attackers);
        act(&mut game, Action::Attack { card });
        act(&mut game, Action::FinishAttackers);
        pass_until(&mut game, |game| {
            game.state
                .stack
                .iter()
                .any(|item| item.kind == StackKind::DelayedReturn)
        });
        assert_eq!(game.state.step, Step::End);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand, "{name}");
    }
}

#[test]
fn dash_companion_abilities_preserve_growth_upkeep_and_must_attack() {
    let mut game = scenario(P);
    let berserker = put(&mut game, P, "Lightning Berserker", Zone::Battlefield);
    put(&mut game, P, "Pitiless Horde", Zone::Battlefield);
    let brute = put(&mut game, P, "Sprinting Warbrute", Zone::Battlefield);
    activate(&mut game, berserker, 0, None);
    settle(&mut game);
    assert_eq!(stats(&game, berserker), (2, 1));

    pass_until(&mut game, |game| game.state.pending == Pending::Attackers);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: brute });
    act(&mut game, Action::FinishAttackers);
    pass_until(&mut game, |game| {
        game.state.active == P && game.state.step == Step::Upkeep && !game.state.stack.is_empty()
    });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
    assert_eq!(stats(&game, berserker), (1, 1));
}

#[test]
fn warbringer_reduces_dash_only_and_forerunners_count_friendlies_in_every_zone() {
    let mut game = scenario(P);
    let forerunners = put(&mut game, P, "Kolaghan Forerunners", Zone::Hand);
    let warbringer = put(&mut game, P, "Warbringer", Zone::Battlefield);
    let ally = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, forerunners), (2, 3));

    game.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    assert!(
        !game
            .legal_actions()
            .contains(&Action::AnnounceCast { card: forerunners })
    );
    let action = dash(&game, forerunners);
    act(&mut game, action);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 1, 0, 0]
    );
    settle(&mut game);
    assert_eq!(stats(&game, forerunners), (3, 3));
    game.record_control(game.object_ref(warbringer), Q, None);
    assert_eq!(stats(&game, forerunners), (2, 3));
    game.move_object(ally, Zone::Graveyard);
    assert_eq!(stats(&game, forerunners), (1, 3));
}

fn morph(game: &mut Game, card: CardId) -> ObjectRef {
    act(game, Action::AnnounceMorph { card });
    pay(game);
    settle(game);
    let public = game.observe(Q).face_down_permanents.last().unwrap().object;
    assert_ne!(public.card, card);
    assert_eq!(
        game.observe(Q)
            .face_down_permanents
            .last()
            .unwrap()
            .underlying,
        None
    );
    assert_eq!(stats(game, public.card), (2, 2));
    assert_eq!(game.keywords(public.card), Keywords::NONE);
    public
}

fn turn_up(game: &mut Game, object: ObjectRef, cost: ManaCost) {
    act(game, Action::BeginMorphFaceUp { object, cost });
    choose(game, |action| matches!(action, Action::PayFaceUp { .. }));
    assert_eq!(game.object_ref(object.card), object);
    assert_eq!(game.counter_count(object.card, CounterKind::PlusOne), 1);
}

#[test]
fn actual_megamorph_cards_turn_up_without_ward_and_get_one_counter() {
    for (name, cost, result, keywords) in [
        ("Ire Shaman", ManaCost::RED, (3, 2), Keywords::MENACE),
        (
            "Kolaghan Stormsinger",
            ManaCost::RED,
            (2, 2),
            Keywords::HASTE,
        ),
        (
            "Marang River Skeleton",
            ManaCost::with_symbols(3, &[ChoiceColor::Black]),
            (2, 2),
            Keywords::NONE,
        ),
        (
            "Marsh Hulk",
            ManaCost::with_symbols(6, &[ChoiceColor::Black]),
            (5, 7),
            Keywords::NONE,
        ),
        (
            "Silumgar Assassin",
            ManaCost::with_symbols(2, &[ChoiceColor::Black]),
            (3, 2),
            Keywords::NO_GREATER_POWER_BLOCKERS,
        ),
        (
            "Stormcrag Elemental",
            ManaCost::with_symbols(4, &[ChoiceColor::Red; 2]),
            (6, 6),
            Keywords::TRAMPLE,
        ),
        (
            "Stormwing Dragon",
            ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
            (4, 4),
            Keywords::FLYING.union(Keywords::FIRST_STRIKE),
        ),
    ] {
        let mut game = scenario(P);
        let card = put(&mut game, P, name, Zone::Hand);
        let object = morph(&mut game, card);
        turn_up(&mut game, object, cost);
        let card = object.card;
        assert_eq!(stats(&game, card), result, "{name}");
        assert!(game.keywords(card).contains(keywords), "{name}");
    }
}

#[test]
fn ire_shaman_grants_this_turn_play_for_the_exact_exiled_card() {
    let mut game = scenario(P);
    let shaman = put(&mut game, P, "Ire Shaman", Zone::Hand);
    let top = put(&mut game, P, "Mountain", Zone::Library);
    let object = morph(&mut game, shaman);
    turn_up(&mut game, object, ManaCost::RED);
    settle(&mut game);
    let exiled = game.object_ref(top);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    let mut expired = game.clone();
    choose(&mut game, |action| {
        matches!(
            action, Action::PlayExileAllowanceLand { object, .. } if *object == exiled
        )
    });
    assert!(game.on_battlefield(top));
    pass_until(&mut expired, |game| {
        game.state.turn > 4 && game.state.step == Step::Main1
    });
    assert!(!expired.legal_actions().iter().any(|action| matches!(
        action, Action::PlayExileAllowanceLand { object, .. } if *object == exiled
    )));
    assert_eq!(expired.object_view(top).zone, Zone::Exile);
}

#[test]
fn turned_up_stormsinger_and_stormwing_affect_the_exact_target_or_cohort() {
    let mut game = scenario(P);
    let singer = put(&mut game, P, "Kolaghan Stormsinger", Zone::Hand);
    let wing = put(&mut game, P, "Stormwing Dragon", Zone::Hand);
    let ally = put(&mut game, P, "Sparktongue Dragon", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Sparktongue Dragon", Zone::Battlefield);
    let object = morph(&mut game, singer);
    let singer = object.card;
    turn_up(&mut game, object, ManaCost::RED);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    settle(&mut game);
    assert!(game.keywords(enemy).contains(Keywords::HASTE));
    assert!(!game.keywords(ally).contains(Keywords::HASTE));

    let object = morph(&mut game, wing);
    let wing = object.card;
    turn_up(
        &mut game,
        object,
        ManaCost::with_symbols(5, &[ChoiceColor::Red; 2]),
    );
    settle(&mut game);
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(wing, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(enemy, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(singer, CounterKind::PlusOne), 1);
}

#[test]
fn skeleton_regenerates_without_changing_incarnation() {
    let mut game = scenario(P);
    let skeleton = put(&mut game, P, "Marang River Skeleton", Zone::Battlefield);
    let doom = put(&mut game, P, "Murder", Zone::Hand);
    let exact = game.object_ref(skeleton);
    activate(&mut game, skeleton, 0, None);
    settle(&mut game);
    cast(&mut game, doom, Some(Target::Card(skeleton)));
    settle(&mut game);
    assert_eq!(game.object_ref(skeleton), exact);
    assert!(game.on_battlefield(skeleton));
    assert!(game.object_view(skeleton).tapped);
}

#[test]
fn assassin_and_zurgo_recompute_their_opposite_power_restrictions() {
    let mut game = scenario(P);
    let assassin = put(&mut game, P, "Silumgar Assassin", Zone::Battlefield);
    let weaker = put(&mut game, P, "Llanowar Elves", Zone::Battlefield);
    let giant = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let zurgo = put(&mut game, Q, "Zurgo Bellstriker", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: assassin });
    act(&mut game, Action::Attack { card: weaker });
    act(&mut game, Action::FinishAttackers);
    resolve_top(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);

    let block = |blocker, attacker| Action::Block { blocker, attacker };
    reject(&mut game, block(giant, assassin));
    reject(&mut game, block(zurgo, assassin));
    assert!(game.legal_actions().contains(&block(zurgo, weaker)));
    game.add_counter(assassin, CounterKind::PlusOne, 1);
    assert!(game.legal_actions().contains(&block(giant, assassin)));
    game.add_counter(weaker, CounterKind::PlusOne, 1);
    reject(&mut game, block(zurgo, weaker));

    let mut game = scenario(P);
    let assassin = put(&mut game, P, "Silumgar Assassin", Zone::Hand);
    let small = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let large = put(&mut game, Q, "Rumbling Baloth", Zone::Battlefield);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let object = morph(&mut game, assassin);
    turn_up(
        &mut game,
        object,
        ManaCost::with_symbols(2, &[ChoiceColor::Black]),
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn choose_sacrifice(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::Sacrifice { object });
}

fn exploit(game: &mut Game, card: CardId) {
    cast(game, card, None);
    resolve_top(game);
    resolve_top(game);
    assert_eq!(game.state.pending, Pending::EffectChoice { player: P });
}

fn assert_token(game: &Game, token: CardId, subtype: &str, size: (i128, i128), color: u8) {
    let view = game.object_view(token);
    assert!(view.is_token());
    assert_eq!(stats(game, token), size);
    assert_eq!(view.colors, color);
    assert!(game.has_subtype(token, subtype));
}

#[test]
fn exploit_pays_only_for_an_actual_victim_and_resolves_a_distinct_black_payoff() {
    let mut game = scenario(P);
    let minister = put(&mut game, P, "Minister of Pain", Zone::Hand);
    let caller = put(&mut game, P, "Rakshasa Gravecaller", Zone::Hand);
    let victim = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, Q, "Silvercoat Lion", Zone::Battlefield);
    let small = put(&mut game, Q, "Llanowar Elves", Zone::Battlefield);

    exploit(&mut game, minister);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(stats(&decline, foe), (2, 2));
    assert!(decline.on_battlefield(small));

    choose_sacrifice(&mut game, victim);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(stats(&game, foe), (2, 2));
    game.move_object(minister, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, foe), (1, 1));
    assert_eq!(game.object_view(small).zone, Zone::Graveyard);

    exploit(&mut game, caller);
    choose_sacrifice(&mut game, caller);
    settle(&mut game);
    assert_eq!(game.object_view(caller).zone, Zone::Graveyard);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for id in tokens {
        assert_token(&game, id, "Zombie", (2, 2), colors::BLACK);
    }
}

#[test]
fn sidisi_can_self_exploit_and_choose_whether_to_search_privately() {
    let mut game = scenario(P);
    let sidisi = put(&mut game, P, "Sidisi, Undead Vizier", Zone::Hand);
    let found = put(&mut game, P, "Murder", Zone::Library);
    exploit(&mut game, sidisi);
    assert!(game.keywords(sidisi).contains(Keywords::DEATHTOUCH));
    choose_sacrifice(&mut game, sidisi);
    resolve_top(&mut game);
    assert_eq!(game.object_view(sidisi).zone, Zone::Graveyard);

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(found).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(P).search_choice.is_some());
    assert!(game.observe(Q).search_choice.is_none());
    act(&mut game, Action::ChooseSearch { card: found });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    assert!(!game.observe(Q).known_hand.contains(&game.object_ref(found)));
}

#[test]
fn trove_plays_a_linked_land_and_only_one_linked_spell_from_the_same_incarnation() {
    let mut game = scenario(P);
    let trove = put(&mut game, P, "Hedonist's Trove", Zone::Hand);
    let first = put(&mut game, Q, "Divination", Zone::Graveyard);
    let second = put(&mut game, Q, "Shock", Zone::Graveyard);
    let land = put(&mut game, Q, "Island", Zone::Graveyard);
    let own = put(&mut game, P, "Forest", Zone::Graveyard);
    cast(&mut game, trove, None);
    resolve_top(&mut game);
    choose_target(&mut game, Target::Player(Q));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    let source = game.object_ref(trove);
    let linked = |game: &Game, id| Action::AnnounceLinkedPaid {
        object: game.object_ref(id),
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    let land = Action::PlayLinkedPaidLand {
        object: game.object_ref(land),
        source,
        face: CastFace::Normal,
    };
    act(&mut game, land);
    assert!(game.observe(P).source_play_uses.is_empty());
    let first_action = linked(&game, first);
    act(&mut game, first_action);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(P).source_play_uses.len(), 1);
    let second_action = linked(&game, second);
    reject(&mut game, second_action.clone());

    pass_until(&mut game, |game| {
        game.state.active == P && game.state.step == Step::Main1 && game.state.turn > 3
    });
    game.state.players[P.index()].mana[ChoiceColor::Red.index()] = 1;
    assert!(game.legal_actions().contains(&second_action));
    game.move_object(trove, Zone::Exile);
    reject(&mut game, second_action);
}

#[test]
fn risen_executioner_charges_for_other_creature_cards_and_buffs_other_friendly_zombies() {
    let mut game = scenario(P);
    let risen = put(&mut game, P, "Risen Executioner", Zone::Graveyard);
    put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, P, "Opt", Zone::Graveyard);
    put(&mut game, Q, "Grizzly Bears", Zone::Graveyard);
    let zombie = put(&mut game, P, "Walking Corpse", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    let normal = [0, 0, 2, 0, 0, 2];
    game.state.players[P.index()].mana = normal;
    let from_yard = Action::AnnounceGraveyardAdditionalCosts { card: risen };
    reject(&mut game, from_yard.clone());

    let mut from_hand = game.clone();
    from_hand.move_object(risen, Zone::Hand);
    cast(&mut from_hand, risen, None);
    assert_eq!(
        from_hand.state.stack.last().unwrap().cast.unwrap().payment,
        normal
    );

    game.state.players[P.index()].mana[5] += 1;
    act(&mut game, from_yard);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 2, 0, 0, 3]
    );
    settle(&mut game);
    assert!(game.keywords(risen).contains(Keywords::CANT_BLOCK));
    assert_eq!(stats(&game, risen), (4, 3));
    assert_eq!(stats(&game, zombie), (3, 3));
    assert_eq!(stats(&game, foreign), (2, 2));
}

#[test]
fn foul_renewal_and_volcanic_vision_use_their_exact_returned_cards() {
    let mut game = scenario(P);
    let renewal = put(&mut game, P, "Foul Renewal", Zone::Hand);
    let vision = put(&mut game, P, "Volcanic Vision", Zone::Hand);
    let returned = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let creature = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let ally = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    announce(
        &mut game,
        renewal,
        &[Target::Card(returned), Target::Card(creature)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
    assert_eq!(stats(&game, creature), (4, 4));
    cast(&mut game, vision, Some(Target::Card(renewal)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ally).damage, 0);
    assert_eq!(game.object_view(vision).zone, Zone::Exile);
    assert_eq!(game.object_view(renewal).zone, Zone::Hand);
}

#[test]
fn self_inflicted_wound_uses_an_opponents_untargeted_green_or_white_sacrifice() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Self-Inflicted Wound", Zone::Hand);
    let green = put(&mut game, Q, "Paradise Druid", Zone::Battlefield);
    let white = put(&mut game, Q, "Silvercoat Lion", Zone::Battlefield);
    let black = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Player(Q)));
    let mut no_victim = game.clone();
    for card in [green, white] {
        no_victim.move_object(card, Zone::Exile);
    }
    settle(&mut no_victim);
    assert_eq!(no_victim.state.players[Q.index()].life, 20);
    resolve_top(&mut game);
    assert_eq!(game.actor(), Some(Q));
    assert!(game.keywords(green).contains(Keywords::HEXPROOF));
    for card in [green, white] {
        assert!(game.legal_actions().contains(&Action::Sacrifice {
            object: game.object_ref(card)
        }));
    }
    assert!(!game.legal_actions().contains(&Action::Sacrifice {
        object: game.object_ref(black)
    }));
    choose_sacrifice(&mut game, green);
    settle(&mut game);
    assert_eq!(game.object_view(green).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn qal_sisma_charges_the_declaring_player_to_attack_or_block() {
    let mut game = scenario(P);
    let attacker = put(&mut game, P, "Qal Sisma Behemoth", Zone::Battlefield);
    let blocker = put(&mut game, Q, "Qal Sisma Behemoth", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.players[P.index()].mana = [0; 6];
    game.state.players[Q.index()].mana = [0; 6];
    let attack = Action::Attack { card: attacker };
    reject(&mut game, attack.clone());
    let payment = [0, 0, 0, 0, 0, 2];
    game.state.players[P.index()].mana = payment;
    act(&mut game, attack);
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(P).attack_payment.unwrap().generic, 2);
    act(&mut game, Action::PayAttackCost { payment });

    resolve_top(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);
    let block = Action::Block { blocker, attacker };
    reject(&mut game, block.clone());
    game.state.players[Q.index()].mana = payment;
    act(&mut game, block);
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.observe(Q).block_payment.unwrap().generic, 2);
    act(&mut game, Action::PayBlockCost { payment });
    assert_eq!(game.state.blocks.as_slice(), &[(blocker, attacker)]);
}

#[test]
fn zombie_horror_factory_uses_its_battlefield_creation_size() {
    let mut game = scenario(P);
    let corpseweft = put(&mut game, P, "Corpseweft", Zone::Battlefield);
    let one = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let two = put(&mut game, P, "Hill Giant", Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: corpseweft,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for id in [one, two] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    act(&mut game, Action::FinishAdditionalCostGroup);
    pay(&mut game);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    assert_token(&game, tokens[0], "Zombie", (4, 4), colors::BLACK);
    assert!(game.has_subtype(tokens[0], "Horror"));
    assert!(game.object_view(tokens[0]).tapped);
}

#[test]
fn formidable_crater_and_whisperer_observe_threshold_then_apply_exact_effects() {
    let mut game = scenario(P);
    let crater = put(&mut game, P, "Crater Elemental", Zone::Battlefield);
    let whisperer = put(&mut game, P, "Dragon Whisperer", Zone::Battlefield);
    let target = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    for (card, ability) in [(crater, 1), (whisperer, 2)] {
        reject(
            &mut game,
            Action::AnnounceActivate {
                card,
                ability,
                counter_payment: Counters::default(),
            },
        );
    }

    let ally = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    activate(&mut game, crater, 1, None);
    let mut crater_branch = game.clone();
    crater_branch.move_object(ally, Zone::Exile);
    settle(&mut crater_branch);
    assert_eq!(stats(&crater_branch, crater), (8, 6));
    activate(&mut crater_branch, crater, 0, Some(Target::Card(target)));
    assert_eq!(crater_branch.object_view(crater).zone, Zone::Graveyard);
    settle(&mut crater_branch);
    assert_eq!(crater_branch.object_view(target).zone, Zone::Graveyard);

    settle(&mut game);
    activate(&mut game, whisperer, 0, None);
    settle(&mut game);
    assert!(game.keywords(whisperer).contains(Keywords::FLYING));
    activate(&mut game, whisperer, 1, None);
    settle(&mut game);
    assert_eq!(stats(&game, whisperer), (3, 2));
    activate(&mut game, whisperer, 2, None);
    game.move_object(crater, Zone::Graveyard);
    game.move_object(ally, Zone::Exile);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    assert_token(&game, tokens[0], "Dragon", (4, 4), colors::RED);
    assert!(game.keywords(tokens[0]).contains(Keywords::FLYING));
}

#[test]
fn damnable_pact_draws_and_then_charges_the_selected_player_the_same_x() {
    let mut game = scenario(P);
    let card = put(&mut game, P, "Damnable Pact", Zone::Hand);
    let one = put(&mut game, Q, "Island", Zone::Library);
    let two = put(&mut game, Q, "Opt", Zone::Library);
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseX { value: 2 });
    choose_target(&mut game, Target::Player(Q));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(one).zone, Zone::Hand);
    assert_eq!(game.object_view(two).zone, Zone::Hand);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn deadly_wanderings_and_virulent_plague_follow_live_creature_status() {
    let mut game = scenario(P);
    let sole = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let wanderings = put(&mut game, P, "Deadly Wanderings", Zone::Hand);
    let plague = put(&mut game, P, "Virulent Plague", Zone::Hand);
    cast(&mut game, wanderings, None);
    settle(&mut game);
    assert_eq!(stats(&game, sole), (3, 3));
    game.move_object(other, Zone::Exile);
    assert_eq!(stats(&game, sole), (5, 3));
    assert!(
        game.keywords(sole)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );

    let fodder = put(&mut game, P, "Dragon Fodder", Zone::Hand);
    cast(&mut game, fodder, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).count(), 2);
    assert_eq!(stats(&game, sole), (3, 3));
    let tokens = put(&mut game, Q, "Raise the Alarm", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, tokens, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(Q).count(), 2);
    let treasure = put(&mut game, P, "Pirate's Pillage", Zone::Hand);
    let discard = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: treasure });
    let object = game.object_ref(discard);
    for _ in 0..5 {
        if game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::PayCosts { .. } | Action::ChooseCastCost { .. }
            ) || matches!(action, Action::ChooseAdditionalCost { object: paid } if *paid == object)
        });
    }
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    settle(&mut game);
    let saved: Vec<_> = game
        .controlled_token_ids(P)
        .filter(|&id| !game.object_view(id).is_creature())
        .collect();
    assert_eq!(saved.len(), 2);

    cast(&mut game, plague, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(P).collect::<Vec<_>>(), saved);
    assert_eq!(game.controlled_token_ids(Q).count(), 0);
    assert_eq!(stats(&game, sole), (5, 3));
}

#[test]
fn deathbringer_checks_its_hand_cast_and_the_other_creature_count_twice() {
    let mut game = scenario(P);
    let regent = put(&mut game, P, "Deathbringer Regent", Zone::Hand);
    let creatures =
        [P, P, Q, Q, Q].map(|owner| put(&mut game, owner, "Grizzly Bears", Zone::Battlefield));
    let mut below = game.clone();
    below.move_object(creatures[0], Zone::Exile);
    cast(&mut below, regent, None);
    settle(&mut below);
    assert!(below.on_battlefield(creatures[1]));
    assert!(below.on_battlefield(creatures[4]));

    let mut from_grave = game.clone();
    from_grave.move_object(regent, Zone::Graveyard);
    from_grave.grant_graveyard_permission(
        P,
        from_grave.object_ref(regent),
        GraveyardCastKind::Cast,
    );
    act(&mut from_grave, Action::AnnounceCast { card: regent });
    pay(&mut from_grave);
    settle(&mut from_grave);
    assert!(from_grave.on_battlefield(regent));
    assert!(
        creatures
            .into_iter()
            .all(|creature| from_grave.on_battlefield(creature))
    );

    cast(&mut game, regent, None);
    resolve_top(&mut game);
    let mut disrupted = game.clone();
    disrupted.move_object(creatures[0], Zone::Exile);
    settle(&mut disrupted);
    assert!(disrupted.on_battlefield(creatures[4]));
    settle(&mut game);
    assert!(game.on_battlefield(regent));
    assert!(game.keywords(regent).contains(Keywords::FLYING));
    for creature in creatures {
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    }
}

#[test]
fn descent_replaces_only_successful_destructions_for_each_current_controller() {
    let mut game = scenario(P);
    let descent = put(&mut game, P, "Descent of the Dragons", Zone::Hand);
    let own = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let changing = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let saved = put(&mut game, Q, "Hazoret the Fervent", Zone::Battlefield);
    assert!(game.keywords(saved).contains(Keywords::INDESTRUCTIBLE));
    let mut zero = game.clone();
    announce(&mut zero, descent, &[]);
    settle(&mut zero);
    assert!(zero.on_battlefield(own));
    assert_eq!(zero.controlled_token_ids(P).count(), 0);

    announce(
        &mut game,
        descent,
        &[
            Target::Card(own),
            Target::Card(changing),
            Target::Card(saved),
        ],
    );
    game.record_control(game.object_ref(changing), Q, None);
    settle(&mut game);
    assert!(game.on_battlefield(saved));
    for player in [P, Q] {
        let tokens: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(tokens.len(), 1);
        assert_token(&game, tokens[0], "Dragon", (4, 4), colors::RED);
        assert!(game.keywords(tokens[0]).contains(Keywords::FLYING));
    }
}

fn dragon_spell(game: &mut Game, card: CardId, target: Target, reveal: Option<CardId>) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::ChooseCastBehold {
            pay: reveal.is_some(),
        },
    );
    choose_target(game, target);
    pay(game);
    if let Some(reveal) = reveal {
        choose(game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
        let object = game.object_ref(reveal);
        assert!(!game.observe(Q).known_hand.contains(&object));
        assert!(game.observe(Q).behold_cost.is_none());
        act(game, Action::ChooseBeholdCost { object });
        assert!(game.observe(Q).known_hand.contains(&object));
        assert_eq!(game.object_view(reveal).zone, Zone::Hand);
    }
}

#[test]
fn dragon_reveal_or_control_qualifies_roar_and_invocation_independently() {
    for (control, reveal) in [(false, false), (true, false), (false, true)] {
        let mut game = scenario(P);
        let roar = put(&mut game, P, "Draconic Roar", Zone::Hand);
        let invocation = put(&mut game, P, "Foul Tongue Invocation", Zone::Hand);
        let victim = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
        let other = put(&mut game, Q, "Walking Corpse", Zone::Battlefield);
        let standing = control.then(|| put(&mut game, P, "Shivan Dragon", Zone::Battlefield));
        let witness = reveal.then(|| put(&mut game, P, "Shivan Dragon", Zone::Hand));
        dragon_spell(&mut game, roar, Target::Card(victim), witness);
        game.record_control(game.object_ref(victim), Q, None);
        let mut roar_only = game.clone();
        if let Some(id) = standing {
            roar_only.move_object(id, Zone::Exile);
        }
        settle(&mut roar_only);
        assert_eq!(roar_only.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(
            roar_only.state.players[Q.index()].life,
            if control || reveal { 17 } else { 20 }
        );
        settle(&mut game);

        let witness = if reveal {
            // Reuse the revealed Dragon, whose exact hand ref remains public.
            witness
        } else {
            None
        };
        act(&mut game, Action::AnnounceCast { card: invocation });
        act(
            &mut game,
            Action::ChooseCastBehold {
                pay: witness.is_some(),
            },
        );
        choose_target(&mut game, Target::Player(Q));
        pay(&mut game);
        if let Some(id) = witness {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseBeholdCost { object });
        }
        resolve_top(&mut game);
        choose_sacrifice(&mut game, other);
        settle(&mut game);
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
        assert_eq!(
            game.state.players[P.index()].life,
            if control || reveal { 24 } else { 20 }
        );
    }
}

#[test]
fn dragon_tempest_gives_haste_and_uses_the_departed_entrant_as_its_damage_source() {
    let mut game = scenario(P);
    let tempest = put(&mut game, P, "Dragon Tempest", Zone::Battlefield);
    let sorin = put(&mut game, P, "Sorin, Vengeful Bloodlord", Zone::Battlefield);
    game.add_counter(sorin, CounterKind::Loyalty, 4);
    let flying = put(&mut game, P, "Inspiring Overseer", Zone::Hand);
    put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Hand);

    cast(&mut game, flying, None);
    loop {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            Pending::Priority if !game.state.stack.is_empty() => act(&mut game, Action::Pass),
            Pending::Priority => break,
            ref other => panic!("unexpected decision {other:?}"),
        }
    }
    assert!(game.keywords(flying).contains(Keywords::HASTE));
    let before_life = game.state.players[P.index()].life;
    assert_eq!(game.state.players[Q.index()].life, 20);

    cast(&mut game, dragon, None);
    resolve_top(&mut game);
    while !matches!(game.state.pending, Pending::Priority) {
        choose(&mut game, |action| {
            matches!(
                action,
                Action::PutTrigger { .. }
                    | Action::ChooseTarget {
                        target: Target::Player(Q)
                    }
            )
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.keywords(dragon).contains(Keywords::LIFELINK));
    let mut departed = game.clone();
    departed.move_object(dragon, Zone::Graveyard);
    departed.move_object(tempest, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.state.players[Q.index()].life, 19);
    assert_eq!(departed.state.players[P.index()].life, before_life + 1);

    settle(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::HASTE));
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.state.players[P.index()].life, before_life + 2);
}

#[test]
fn shriek_counts_attacking_creatures_and_berserker_discounts_only_the_next_spell() {
    let mut game = scenario(P);
    let berserker = put(&mut game, P, "Hardened Berserker", Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let shriek = put(&mut game, P, "Foul-Tongue Shriek", Zone::Hand);
    let first = put(&mut game, P, "Murder", Zone::Hand);
    let second = put(&mut game, P, "Murder", Zone::Hand);
    let targets = [(); 2].map(|_| put(&mut game, Q, "Grizzly Bears", Zone::Battlefield));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: berserker });
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);

    let mut drain = game.clone();
    cast(&mut drain, shriek, Some(Target::Player(Q)));
    settle(&mut drain);
    assert_eq!(drain.state.players[Q.index()].life, 18);
    assert_eq!(drain.state.players[P.index()].life, 22);
    drain.state.players[P.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut drain, Action::AnnounceCast { card: first });

    game.state.players[P.index()].mana = [0, 0, 2, 0, 0, 0];
    cast(&mut game, first, Some(Target::Card(targets[0])));
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 2, 0, 0, 0]
    );
    settle(&mut game);
    game.state.players[P.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: second });
    assert!(game.on_battlefield(targets[1]));
}

#[test]
fn red_removal_enforces_live_target_qualifications_and_rending_cannot_be_countered() {
    let mut game = scenario(P);
    let volley = put(&mut game, P, "Rending Volley", Zone::Hand);
    let roast = put(&mut game, P, "Roast", Zone::Hand);
    let price = put(&mut game, P, "Ultimate Price", Zone::Hand);
    let flyer = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    let ground = put(&mut game, Q, "Qal Sisma Behemoth", Zone::Battlefield);
    let multicolored = put(&mut game, Q, "Good-Fortune Unicorn", Zone::Battlefield);
    let mono = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let colorless = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let counter = put(&mut game, Q, "Counterspell", Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: volley });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    choose_target(&mut game, Target::Card(flyer));
    pay(&mut game);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(volley)));
    settle(&mut game);
    assert_eq!(game.object_view(flyer).zone, Zone::Graveyard);

    let second_flyer = put(&mut game, Q, "Serra Angel", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: roast });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second_flyer),
        },
    );
    choose_target(&mut game, Target::Card(ground));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(ground).zone, Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: price });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(multicolored),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(colorless),
        },
    );
    choose_target(&mut game, Target::Card(mono));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(mono).zone, Zone::Graveyard);
}

#[test]
fn sarkhans_triumph_reveals_only_a_dragon_creature_card_then_shuffles() {
    let mut game = scenario(P);
    let triumph = put(&mut game, P, "Sarkhan's Triumph", Zone::Hand);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Library);
    let other = put(&mut game, P, "Grizzly Bears", Zone::Library);
    cast(&mut game, triumph, None);
    resolve_top(&mut game);
    assert!(game.observe(P).search_choice.is_some());
    assert!(game.observe(Q).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: other });
    let mut empty = game.clone();
    act(&mut empty, Action::FinishSearch);
    settle(&mut empty);
    assert_eq!(empty.object_view(dragon).zone, Zone::Library);

    act(&mut game, Action::ChooseSearch { card: dragon });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(dragon).zone, Zone::Hand);
    assert!(
        game.observe(Q)
            .known_hand
            .contains(&game.object_ref(dragon))
    );
    assert!(!game.observe(Q).known_hand.contains(&game.object_ref(other)));
}

#[test]
fn thunderbreak_damages_only_the_opposing_caster_while_ukud_exchanges_via_deathtouch() {
    let mut game = scenario(P);
    let regent = put(&mut game, Q, "Thunderbreak Regent", Zone::Battlefield);
    let dragon = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let cobra = put(&mut game, P, "Ukud Cobra", Zone::Battlefield);
    let dread = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let hostile = put(&mut game, P, "Shock", Zone::Hand);
    let friendly = put(&mut game, Q, "Shock", Zone::Hand);
    assert!(game.keywords(regent).contains(Keywords::FLYING));
    cast(&mut game, hostile, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert_eq!(game.state.players[Q.index()].life, 20);
    act(&mut game, Action::Pass);
    cast(&mut game, friendly, Some(Target::Card(dragon)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert_eq!(game.state.players[Q.index()].life, 20);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: cobra });
    act(&mut game, Action::FinishAttackers);
    resolve_top(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: dread,
            attacker: cobra,
        },
    );
    pass_until(&mut game, |game| game.state.step == Step::EndCombat);
    assert_eq!(game.object_view(cobra).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dread).zone, Zone::Graveyard);
}
