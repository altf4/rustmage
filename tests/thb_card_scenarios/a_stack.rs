//! Opposing turns, linked exile, spell copies and aggregate stack payments.
use super::a_constellation::{soldiers, target};
use super::a_creatures::{activation, cleanup, passes};
use super::a_grave::play;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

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

const LINKED_OWNER_CAST: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::SpellCharacteristics {
                colors: 0,
                min_mana: 0,
                max_mana: 4,
            })),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::CastLinkedExileFreeByOwner],
        ),
    ],
    ..CardRules::EMPTY
};

const OFFER_OPPONENT_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::CastRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};

const SWEEP_STACK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileSpellsAndCounterAbilities],
    ),
    ..CardRules::EMPTY
};

#[test]
fn linked_spell_exile_lets_its_owner_recast_immediately_with_fresh_costs() {
    let p = Player::P0;
    let owner = p.other();
    let queller = Card::from_name("Grizzly Bears").unwrap();
    let offer = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(queller, &LINKED_OWNER_CAST), (offer, &OFFER_OPPONENT_TOP)]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, queller, Zone::Hand);
    let spell = put(&mut game, owner, "Thrill of Possibility", Zone::Library);
    let original_payment = put(&mut game, p, "Mountain", Zone::Hand);
    let recast_payment = put(&mut game, owner, "Island", Zone::Hand);
    let unrelated = put(&mut game, owner, "Divination", Zone::Exile);
    let hidden = put(&mut game, owner, "Mind Stone", Zone::Exile);
    let hidden_ref = game.object_ref(hidden);
    game.remember_face_down_exile(hidden_ref, 1 << owner.index(), None);
    let destruction = put(&mut game, p, "Murder", Zone::Hand);
    let offer = spawn(&mut game, p, offer, Zone::Hand);
    cast(&mut game, offer, None);
    passes(&mut game);

    let cast_exile = |object| Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    };
    let first_exile = game.object_ref(spell);
    act(&mut game, cast_exile(first_exile));
    let original_payment = game.object_ref(original_payment);
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: original_payment,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        act(&mut game, Action::PayCosts { payment: [0; 6] });
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.state.stack.last().unwrap().controller, p);

    assert_eq!(game.actor(), Some(p));
    cast(&mut game, source, None);
    passes(&mut game);
    aim(&mut game, Target::Spell(spell));
    passes(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let linked_exile = game.object_ref(spell);
    assert_ne!(linked_exile, first_exile);

    let mut stale = game.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Exile);
    cast(&mut stale, destruction, Some(Target::Card(source)));
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Exile);

    cast(&mut game, destruction, Some(Target::Card(source)));
    passes(&mut game);
    passes(&mut game);
    assert_eq!(
        game.state.pending,
        Pending::ResolutionCasts { player: owner }
    );
    for seat in [p, owner] {
        let view = game.observe(seat).resolution_free_casts.unwrap();
        assert_eq!(view.player, owner);
        assert_eq!(view.remaining, [linked_exile]);
    }
    let before = game.snapshot();
    assert_eq!(
        game.apply(p, cast_exile(linked_exile)),
        Err(Error::WrongActor)
    );
    assert_eq!(game.snapshot(), before);
    for object in [first_exile, game.object_ref(unrelated), hidden_ref] {
        reject(&mut game, cast_exile(object));
    }
    let mut decline = game.clone();
    branch(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(spell).zone, Zone::Exile);
    assert_eq!(decline.object_view(recast_payment).zone, Zone::Hand);
    assert!(!decline.legal_actions().contains(&cast_exile(linked_exile)));

    let money = game.state.players[owner.index()].mana;
    branch(&mut game, cast_exile(linked_exile));
    reject(
        &mut game,
        Action::ChooseAdditionalCost {
            object: original_payment,
        },
    );
    let recast_payment = game.object_ref(recast_payment);
    branch(
        &mut game,
        Action::ChooseAdditionalCost {
            object: recast_payment,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        branch(&mut game, Action::PayCosts { payment: [0; 6] });
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        branch(&mut game, Action::FinishResolutionCasts);
    }
    assert_eq!(game.state.stack.last().unwrap().controller, owner);
    assert_eq!(game.state.players[owner.index()].mana, money);
    assert_eq!(game.object_view(recast_payment.card).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn stack_sweep_exiles_spells_and_counters_independent_abilities_for_both_players() {
    let p = Player::P0;
    let q = p.other();
    let sweep = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP_STACK)]);
    let mut game = scenario(p);
    let omen = put(&mut game, p, "Omen of the Sun", Zone::Hand);
    let pegasus = put(&mut game, p, "Sunmane Pegasus", Zone::Battlefield);
    let first = put(&mut game, p, "Hullbreaker Horror", Zone::Hand);
    let second = put(&mut game, q, "Shock", Zone::Hand);
    let observer = put(
        &mut game,
        q,
        "Baral, Chief of Compliance",
        Zone::Battlefield,
    );
    let sweep_card = spawn(&mut game, q, sweep, Zone::Hand);
    cast(&mut game, omen, None);
    passes(&mut game);
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::TriggeredAbility { .. }
    ));
    act(&mut game, activation(pegasus, 0));
    pay(&mut game);
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::ActivatedAbility { .. }
    ));
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    cast(&mut game, second, Some(Target::Player(p)));
    cast(&mut game, sweep_card, None);
    act(&mut game, Action::Pass);
    branch(&mut game, Action::Pass);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    assert_eq!(game.object_view(sweep_card).zone, Zone::Graveyard);
    assert!(game.on_battlefield(omen));
    assert!(game.on_battlefield(pegasus));
    assert!(game.on_battlefield(observer));
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.controlled_token_ids(p).count(), 0);
}

#[test]
fn linked_spell_exile_offers_doubled_trigger_links_in_owner_order() {
    let active = Player::P0;
    let other = active.other();
    let body = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(body, &LINKED_OWNER_CAST)]);
    let mut game = scenario(active);
    put(&mut game, active, "Panharmonicon", Zone::Battlefield);
    let queller = spawn(&mut game, active, body, Zone::Hand);
    let first = put(&mut game, active, "Revitalize", Zone::Hand);
    let second = put(&mut game, other, "Shock", Zone::Hand);
    let removal = put(&mut game, active, "Murder", Zone::Hand);
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    cast(&mut game, second, Some(Target::Player(active)));
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(active));
    cast(&mut game, queller, None);
    passes(&mut game);
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    aim(&mut game, Target::Spell(first));
    aim(&mut game, Target::Spell(second));
    settle(&mut game);

    // Link insertion is reverse resolution order. The active owner is
    // offered their card first regardless of the order of those records.
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    cast(&mut game, removal, Some(Target::Card(queller)));
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.actor(), Some(active));
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    let recast = |object| Action::CastExiledDuringResolution {
        face: CastFace::Normal,
        object,
    };
    assert_eq!(
        game.observe(active)
            .resolution_free_casts
            .unwrap()
            .remaining,
        [first]
    );
    reject(&mut game, recast(second));
    let mut alternative = game.clone();
    branch(&mut alternative, recast(first));
    if matches!(alternative.state.pending, Pending::PayCosts { .. }) {
        act(&mut alternative, Action::PayCosts { payment: [0; 6] });
    }
    assert_eq!(alternative.object_view(first.card).zone, Zone::Stack);
    branch(&mut alternative, Action::FinishResolutionCasts);
    assert_eq!(alternative.actor(), Some(other));
    assert!(alternative.legal_actions().contains(&recast(second)));

    branch(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.actor(), Some(other));
    assert_eq!(
        game.observe(other).resolution_free_casts.unwrap().remaining,
        [second]
    );
    branch(&mut game, recast(second));
    aim(&mut game, Target::Player(other));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        act(&mut game, Action::PayCosts { payment: [0; 6] });
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.state.players[other.index()].life, 18);
    assert_eq!(game.object_view(first.card).zone, Zone::Exile);
    assert_eq!(game.object_view(second.card).zone, Zone::Graveyard);
}

#[test]
fn stack_sweep_removes_spell_copies_under_a_prohibition_on_countering() {
    let p = Player::P0;
    let sweep = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP_STACK)]);
    let mut game = scenario(p);
    put(&mut game, p, "Spider-Punk", Zone::Battlefield);
    let pegasus = put(&mut game, p, "Sunmane Pegasus", Zone::Battlefield);
    let sweep_card = spawn(&mut game, p, sweep, Zone::Hand);
    let (spell, copy) = copied_divination(&mut game, p);
    let copied_card = game.state.stack.last().unwrap().source.unwrap().object.card;
    act(&mut game, activation(pegasus, 0));
    pay(&mut game);
    let ability = game.state.stack.last().unwrap().id;
    cast(&mut game, sweep_card, None);
    passes(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert_eq!(game.object_view(copied_card).zone, Zone::Outside);
    assert!(!game.state.stack.iter().any(|item| item.id == copy));
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].id, ability);
    settle(&mut game);
    assert!(game.keywords(pegasus).contains(Keywords::VIGILANCE));
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn stack_sweep_visits_wide_spell_and_ability_cohorts_once_per_phase() {
    let p = Player::P0;
    let sweep = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP_STACK)]);
    let mut widths = Vec::new();
    for (spells, abilities) in [(8, 8), (72, 8), (8, 72), (72, 72)] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [160; 6];
        let sweep_card = spawn(&mut game, p, sweep, Zone::Hand);
        let pegasus = put(&mut game, p, "Sunmane Pegasus", Zone::Battlefield);
        let mut targets = Vec::new();
        for _ in 0..abilities {
            act(&mut game, activation(pegasus, 0));
            act(
                &mut game,
                Action::PayCosts {
                    payment: [1, 0, 0, 0, 0, 1],
                },
            );
        }
        for _ in 0..spells {
            let id = put(&mut game, p, "Revitalize", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: id });
            act(
                &mut game,
                Action::PayCosts {
                    payment: [1, 0, 0, 0, 0, 1],
                },
            );
            targets.push(id);
        }
        cast(&mut game, sweep_card, None);
        act(&mut game, Action::Pass);
        Game::take_stack_spell_batch_rows();
        Game::take_source_departure_witness_rows();
        act(&mut game, Action::Pass);
        let work = Game::take_stack_spell_batch_rows();
        let witnesses = Game::take_source_departure_witness_rows();
        widths.push((spells, abilities, work, witnesses));
        assert!(game.state.stack.is_empty());
        assert!(
            targets
                .iter()
                .all(|&card| game.object_view(card).zone == Zone::Exile)
        );
        assert!(!game.keywords(pegasus).contains(Keywords::VIGILANCE));
        assert!(work >= spells + abilities, "{widths:?}");
        assert!(work <= 40 * (spells + abilities) + 128, "{widths:?}");
        assert!(witnesses < 8 * (spells + abilities) + 32, "{widths:?}");
    }
}

#[test]
fn stack_sweep_preserves_exact_departure_facts_on_an_uncounterable_cast_trigger() {
    const CAST_TRIGGER: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfCast,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::SourceCounterQuantity(CounterKind::PlusOne),
            )],
        )],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let source = Card::from_name("Revitalize").unwrap();
    let sweep = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(source, &CAST_TRIGGER), (sweep, &SWEEP_STACK)]);
    let mut game = scenario(p);
    put(&mut game, p, "Spider-Punk", Zone::Battlefield);
    let watched = spawn(&mut game, p, source, Zone::Hand);
    let other = put(&mut game, p, "Shock", Zone::Hand);
    let sweep = spawn(&mut game, p, sweep, Zone::Hand);
    cast(&mut game, watched, None);
    let departure = game.object_ref(watched);
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::TriggeredAbility { .. }
    ));
    game.add_counter(watched, CounterKind::PlusOne, 3);
    cast(&mut game, other, Some(Target::Player(p.other())));
    game.add_counter(other, CounterKind::PlusOne, 5);
    cast(&mut game, sweep, None);
    act(&mut game, Action::Pass);
    branch(&mut game, Action::Pass);
    assert_eq!(game.object_view(watched).zone, Zone::Exile);
    assert_eq!(game.object_view(other).zone, Zone::Exile);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().object, departure);
    assert_ne!(game.object_ref(watched), departure);
    game.add_counter(watched, CounterKind::PlusOne, 8);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}

#[test]
fn stack_sweep_retires_aftermath_exit_marks_with_linear_work() {
    let p = Player::P0;
    let sweep = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(sweep, &SWEEP_STACK)]);
    for width in [8, 72] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [400; 6];
        let sweep_card = spawn(&mut game, p, sweep, Zone::Hand);
        let unrelated = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        game.mark_exile_on_exit(game.object_ref(unrelated));
        let dreamer = put(&mut game, p, "Goliath Daydreamer", Zone::Battlefield);
        let mut spells = Vec::new();
        for _ in 0..width / 2 {
            let card = put(&mut game, p, "Spring // Mind", Zone::Graveyard);
            act(
                &mut game,
                Action::AnnounceSplit {
                    card,
                    half: SplitHalf::Right,
                    method: CastMethod::Normal,
                    flash_surcharge: false,
                },
            );
            act(
                &mut game,
                Action::PayCosts {
                    payment: [0, 2, 0, 0, 0, 4],
                },
            );
            let view = game.object_view(card);
            assert_eq!(view.zone, Zone::Stack);
            assert!(view.exile_on_exit);
            spells.push(view.reference);
            let dreamt = put(&mut game, p, "Opt", Zone::Hand);
            cast(&mut game, dreamt, None);
            passes(&mut game);
            assert_eq!(game.object_view(dreamt).zone, Zone::Stack);
            spells.push(game.object_ref(dreamt));
        }
        assert_eq!(
            game.state.zone_rules.as_ref().unwrap().dream_exiles.len(),
            width / 2
        );
        game.move_object(dreamer, Zone::Graveyard);
        cast(&mut game, sweep_card, None);
        act(&mut game, Action::Pass);
        Game::take_stack_spell_batch_rows();
        act(&mut game, Action::Pass);
        let rows = Game::take_stack_spell_batch_rows();
        assert!(game.state.stack.is_empty());
        assert!(
            game.state
                .zone_rules
                .as_ref()
                .unwrap()
                .dream_exiles
                .is_empty()
        );
        for spell in spells {
            let after = game.object_view(spell.card);
            assert_eq!(after.zone, Zone::Exile);
            assert_ne!(after.reference, spell);
            assert!(!game.marked_for_exile_on_exit(spell));
        }
        assert!(game.object_view(unrelated).exile_on_exit);
        assert!(
            rows <= 40 * width + 128,
            "{width} spells visited {rows} rows"
        );
    }
}
