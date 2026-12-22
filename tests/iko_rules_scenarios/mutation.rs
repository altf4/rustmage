use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GREEN: ManaCost = ManaCost {
    colored: [0, 0, 0, 0, 1, 0],
    generic: 1,
};
const BLUE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 1,
};
const MUTATOR: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MUTATE.union(Keywords::FLYING),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[GREEN, BLUE],
            from_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfMutates,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::SourceMutations,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
        },
    ],
    ..CardRules::EMPTY
};

const HOST: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};

fn announcement(card: CardId, cost: ManaCost, origin: PaidCastOrigin) -> Action {
    Action::AnnounceMutate {
        card,
        face: CastFace::Normal,
        cost,
        origin,
        flash_surcharge: false,
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_mutation(game: &mut Game, card: CardId, host: CardId, cost: ManaCost) {
    let origin = if game.object_view(card).zone == Zone::Graveyard {
        PaidCastOrigin::GraveyardMutate
    } else {
        PaidCastOrigin::Ordinary
    };
    act(game, announcement(card, cost, origin));
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    assert_eq!(
        game.state
            .stack
            .iter()
            .find(|item| item.kind == StackKind::Spell
                && item.source.is_some_and(|source| source.id == card))
            .unwrap()
            .cast
            .unwrap()
            .method,
        CastMethod::Mutate
    );
}

fn seed(player: Player) -> (Game, CardId, CardId) {
    let mut game = scenario(player);
    let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let card = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    (game, host, card)
}

#[test]
fn only_the_upper_component_names_an_animated_room_for_the_legend_rule() {
    let p = Player::P0;
    let mut g = scenario(p);
    let room = put(
        &mut g,
        p,
        "Bottomless Pool // Locker Room",
        Zone::Battlefield,
    );
    let object = g.object_ref(room);
    g.open_room_on_entry(object, RoomDoor::Left);
    let zur = put(&mut g, p, "Zur, Eternal Schemer", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: zur,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    crate::iko::aim(&mut g, Target::Card(room));
    pay(&mut g);
    settle(&mut g);
    assert!(g.is_creature(room));
    let old = put(&mut g, p, "Vadrok, Apex of Thunder", Zone::Battlefield);
    let spell = put(&mut g, p, "Vadrok, Apex of Thunder", Zone::Hand);
    announce_mutation(
        &mut g,
        spell,
        room,
        ManaCost {
            generic: 1,
            colored: [1, 0, 0, 2, 0, 0],
        },
    );
    passes(&mut g);
    let doors = g.object_view(room).room_doors.unwrap();
    assert!(doors.left && !doors.right);
    let mut below = g.clone();
    crate::iko::branch(
        &mut below,
        Action::ChooseMutationPlacement { on_top: false },
    );
    settle(&mut below);
    assert_eq!(below.object_view(room).name, "Bottomless Pool");
    assert!(below.on_battlefield(old));

    crate::iko::branch(&mut g, Action::ChooseMutationPlacement { on_top: true });
    let merged = g.object_view(room);
    assert_eq!(merged.name, "Vadrok, Apex of Thunder");
    assert_eq!(merged.reference, object);
    assert_eq!(merged.room_doors, Some(doors));
    assert_eq!(merged.colors, g.object_view(old).colors);
    assert_eq!(g.state.pending, Pending::Legend { player: p });
    crate::iko::branch(&mut g, Action::KeepLegend { object });
    settle(&mut g);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    assert!(g.on_battlefield(room));
    assert_eq!(
        g.amount_value(AmountValue::Devotion(ChoiceColor::Red), object, p),
        1
    );
}

#[test]
fn devotion_counts_the_mana_cost_of_the_upper_component_and_its_copy() {
    let p = Player::P1;
    let mut parent = scenario(p);
    let host = put(&mut parent, p, "Grizzly Bears", Zone::Battlefield);
    let parrot = put(&mut parent, p, "Porcuparrot", Zone::Hand);
    announce_mutation(
        &mut parent,
        parrot,
        host,
        ManaCost {
            generic: 2,
            colored: [0, 0, 0, 1, 0, 0],
        },
    );
    passes(&mut parent);
    for on_top in [false, true] {
        let mut g = parent.clone();
        act(&mut g, Action::ChooseMutationPlacement { on_top });
        settle(&mut g);
        let mimic = put(&mut g, p, "Glasspool Mimic // Glasspool Shore", Zone::Hand);
        cast(&mut g, mimic, None);
        passes(&mut g);
        let object = Some(g.object_ref(host));
        act(&mut g, Action::ChooseEntryCopy { object });
        settle(&mut g);
        assert_eq!(g.object_view(mimic).name, g.object_view(host).name);

        let clive = put(
            &mut g,
            p,
            "Clive, Ifrit's Dominant // Ifrit, Warden of Inferno",
            Zone::Hand,
        );
        cast(&mut g, clive, None);
        passes(&mut g);
        order_triggers(&mut g);
        passes(&mut g);
        crate::iko::branch(&mut g, Action::ChooseOptional { accept: true });
        settle(&mut g);
        // Clive contributes two red symbols. Each upper Porcuparrot adds one.
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if on_top { 4 } else { 2 }
        );
    }
}

#[test]
fn positions_retain_identity_and_are_independent_owned_decisions() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MUTATOR),
        (Card::from_name("Bear Cub").unwrap(), &HOST),
    ]);
    let p = Player::P1;
    let (mut game, host, card) = seed(p);
    game.state.objects[host as usize].damage = 1;
    game.state.objects[host as usize].tapped = true;
    game.state.objects[host as usize].counters.plus_one = 1;
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    let old = game.object_ref(host);
    reject(
        &mut game,
        announcement(card, BLUE, PaidCastOrigin::Ordinary),
    );
    announce_mutation(&mut game, card, host, GREEN);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    passes(&mut game);
    for viewer in [p, p.other()] {
        let choice = game.observe(viewer).mutation_placement.unwrap();
        assert_eq!(choice.target, old);
        assert_eq!(choice.spell.card, card);
        assert_eq!(choice.player, p);
    }
    reject(&mut game, Action::Pass);
    let root = game.snapshot();
    let revision = game.revision();
    let place = Action::ChooseMutationPlacement { on_top: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == place)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, place);
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(game.snapshot(), root);
    game.restore(&root).unwrap();
    act(&mut game, Action::ChooseMutationPlacement { on_top: false });
    drop(indexed);
    for (mut branch, expected) in [(raw, (5, 4)), (game, (2, 6))] {
        assert_eq!(branch.object_ref(host), old);
        let view = branch.object_view(host);
        assert!(view.tapped);
        assert_eq!(view.damage, 1);
        assert!(!branch.state.objects[host as usize].summoning_sick);
        assert!(view.keywords.contains(Keywords::FLYING));
        assert!(view.keywords.contains(Keywords::VIGILANCE));
        assert_eq!(stats(&branch, host), expected);
        assert_eq!(branch.object_view(card).zone, Zone::Outside);
        assert_eq!(branch.state.stack.len(), 1);
        let merged = branch.observe(p.other()).merged_permanents;
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].components.len(), 2);
        assert_eq!(
            merged[0].components[0].object.card,
            if expected.0 == 5 { card } else { host }
        );
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].life, 21);
    }
}

#[test]
fn an_illegal_target_enters_normally_but_a_countered_spell_never_enters() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P0;
    let (mut game, host, card) = seed(p);
    announce_mutation(&mut game, card, host, BLUE);
    let mut countered = game.clone();
    let response = put(&mut countered, p, "Essence Scatter", Zone::Hand);
    cast(&mut countered, response, Some(Target::Spell(card)));
    settle(&mut countered);
    assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
    assert_eq!(countered.state.players[0].life, 20);
    let shock = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(host)));
    settle(&mut game);
    assert_eq!(game.object_view(host).zone, Zone::Graveyard);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert!(game.observe(p).merged_permanents.is_empty());
    assert_eq!(game.state.players[0].life, 25);
}

#[test]
fn mutation_targets_use_spell_ownership_and_resolution_keeps_the_host_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let stolen = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[stolen as usize].controller = p;
    put(&mut game, p, "Novice Inspector", Zone::Battlefield);
    let cast = announcement(card, BLUE, PaidCastOrigin::GraveyardMutate);
    reject(&mut game, cast.clone());
    let host = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.state.objects[host as usize].controller = p.other();
    assert!(game.legal_actions().contains(&cast));
    reject(&mut game, Action::AnnounceCast { card });
    announce_mutation(&mut game, card, host, BLUE);
    passes(&mut game);
    assert_eq!(game.actor(), Some(p));
    act(&mut game, Action::ChooseMutationPlacement { on_top: true });
    settle(&mut game);
    assert_eq!(game.object_view(host).controller, p.other());
    assert_eq!(game.state.players[1].life, 21);
    assert_eq!(game.state.players[0].life, 20);
}

const GROUND: CardRules = CardRules {
    keywords: Keywords::MUTATE,
    triggers: &[],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::SourceMutations,
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    ..MUTATOR
};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ReturnDeath(
            ReturnDeathFilter::ControlledCreatureWithoutKeyword(Keywords::FLYING),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDeathCardWithCounters {
            under_controller: false,
            tapped: false,
            counter: CounterKind::Flying,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        rustmage_core::cards::authored::one(TargetRule::Creature),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        rustmage_core::cards::authored::one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const TOP: CardRules = CardRules {
    effect: Effect::Spell(
        rustmage_core::cards::authored::one(TargetRule::Creature),
        &[Instruction::TopLibrary],
    ),
    ..CardRules::EMPTY
};
fn order_triggers(game: &mut Game) {
    for _ in 0..8 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("trigger ordering did not terminate");
}
fn resolve_return(game: &mut Game) {
    passes(game);
    while matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
        let next = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::ChooseEntryTimestamp { .. }))
            .unwrap();
        super::choices_common::branch(game, next);
    }
    settle(game);
}
fn merge(game: &mut Game, card: CardId, host: CardId, on_top: bool) {
    announce_mutation(game, card, host, GREEN);
    passes(game);
    act(game, Action::ChooseMutationPlacement { on_top });
    order_triggers(game);
}
fn twice(game: &mut Game, p: Player, host: CardId, first: CardId) -> CardId {
    merge(game, first, host, true);
    settle(game);
    let next = spawn(game, p, Card::GrizzlyBears, Zone::Hand);
    merge(game, next, host, false);
    next
}
fn order_departure(game: &mut Game, who: Player, zone: Zone, ids: &[CardId]) {
    use super::choices_common::branch;
    assert_eq!(game.actor(), Some(who));
    let mut stale = None;
    for (n, &id) in ids[..ids.len() - 1].iter().enumerate() {
        let order = game.observe(who).merge_ordering_choice.unwrap();
        assert_eq!(order.destination, zone);
        assert_eq!(order.player, who);
        assert_eq!(order.components.len(), ids.len() - n);
        assert!(game.observe(who.other()).merge_ordering_choice.is_none());
        let first = *order
            .components
            .iter()
            .find(|object| object.card == id)
            .unwrap();
        if let Some(first) = stale {
            reject(game, Action::ChooseMergeOrder { first });
        }
        branch(game, Action::ChooseMergeOrder { first });
        stale = Some(first);
    }
}

#[test]
fn duplicate_components_have_independent_triggers_and_freeze_the_last_mutation_count() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.players[0].life, 21);
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(host)));
    passes(&mut g);
    order_departure(&mut g, p, Zone::Graveyard, &[second, host, first]);
    let order = g.observe(p.other()).merge_departure_orders;
    assert_eq!(order.len(), 1);
    assert_eq!(
        order[0].cards,
        [second, host, first].map(|id| g.object_ref(id))
    );
    assert_eq!(g.state.nontoken_creatures_died_this_turn, 1);
    assert!(g.observe(p).merged_permanents.is_empty());
    for id in [host, first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        assert!(g.copy_recipe(g.object_ref(id)).is_none());
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 25);
    assert_eq!(g.mutation_count(g.object_ref(host)), 0);
}

#[test]
fn returned_death_tracks_physical_components_individually_and_uses_their_owners() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &GROUND),
        (Card::from_name("Hill Giant").unwrap(), &WATCH),
    ]);
    let p = Player::P1;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[host as usize].controller = p.other();
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(host)));
    passes(&mut g);
    order_departure(&mut g, p, Zone::Graveyard, &[first, second, host]);
    assert_eq!(g.state.stack.len(), 1, "one permanent died");
    let mut stale = g.clone();
    stale.move_object(first, Zone::Exile);
    stale.move_object(first, Zone::Graveyard);
    resolve_return(&mut stale);
    assert_eq!(stale.object_view(first).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(second).zone, Zone::Battlefield);
    resolve_return(&mut g);
    for id in [host, first, second] {
        let view = g.object_view(id);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(view.controller, p);
        assert_eq!(view.counters.get(CounterKind::Flying), 1);
        assert!(view.keywords.contains(Keywords::FLYING));
    }
    assert_eq!(g.object_view(host).card.name(), "Bear Cub");
    assert!(g.observe(p).merge_departure_orders.is_empty());
    g.state.objects[host as usize].controller = p.other();
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
}

#[test]
fn private_library_order_is_not_the_order_of_the_preexisting_permanent() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &TOP)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    passes(&mut g);
    let mut branch = g.clone();
    order_departure(&mut g, p, Zone::Library, &[second, host, first]);
    order_departure(&mut branch, p, Zone::Library, &[host, first, second]);
    for (game, expected) in [
        (&g, [second, host, first]),
        (&branch, [host, first, second]),
    ] {
        assert_eq!(
            game.state.players[0]
                .library
                .iter()
                .rev()
                .take(3)
                .copied()
                .collect::<Vec<_>>(),
            expected
        );
        assert!(game.observe(p.other()).merge_departure_orders.is_empty());
    }
    assert_eq!(
        serde_json::to_value(g.observe(p.other())).unwrap(),
        serde_json::to_value(branch.observe(p.other())).unwrap()
    );
}

fn payment_goal(p: Player) -> funding::FundingGoal {
    funding::FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    }
}

fn projected_sacrifice(g: &Game, p: Player, sacrifice: CardId, examine: CardId) -> ObjectView {
    use rustmage_core::engine::characteristic_query::CharacteristicQuery;
    let world = funding::FundingState::from_game(g, &payment_goal(p));
    let mut result = None;
    assert!(
        world.cost_departures(&[g.object_ref(sacrifice)], Zone::Graveyard, &mut |next| {
            result = Some(CharacteristicQuery::in_world(next).object_view(examine));
            true
        })
    );
    result.unwrap()
}

#[test]
fn leaving_token_component_recovers_its_creation_exceptions_before_it_ceases_to_exist() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    for top in [false, true] {
        let (mut g, host, spell) = seed(p);
        let original = CopyRecipe::new(g.state.objects[host as usize].card).with_creature_form(
            "Cat",
            0,
            (3, 3),
        );
        g.state.objects[host as usize].copy_kind = CopyKind::Token;
        g.set_copy_recipe(g.object_ref(host), original);
        merge(&mut g, spell, host, top);
        let before = g.snapshot();
        let predicted = projected_sacrifice(&g, p, host, host);
        assert_eq!(before, g.snapshot());
        g.move_object(host, Zone::Graveyard);
        let actual = g.object_view(host);
        assert_eq!(predicted.reference, actual.reference);
        for departed in [actual, predicted] {
            assert_eq!(departed.zone, Zone::Graveyard);
            assert!(departed.is_token());
            assert_eq!(departed.copy_recipe, Some(original));
            assert!(departed.has_subtype("Cat"));
            assert_eq!((departed.power, departed.toughness), (3, 3));
        }
        let physical = g.object_view(spell);
        assert_eq!(physical.zone, Zone::Graveyard);
        assert!(!physical.is_token());
        assert_eq!(physical.copy_recipe, None);
    }
}

#[test]
fn a_mid_payment_transformation_updates_the_token_component_before_departure() {
    use rustmage_core::engine::characteristic_query::CharacteristicQuery;
    let front = Card::from_name("Bear Cub").unwrap();
    let rules = fixture_rules::activate(&[(front, &HOST), (Card::GrizzlyBears, &GROUND)]);
    rules.pair_faces(front, Card::HillGiant);
    let p = Player::P0;
    for top in [false, true] {
        let (mut g, host, spell) = seed(p);
        let mut original = CopyRecipe::new(front).with_creature_form("Cat", 0, (2, 4));
        let target = g.object_ref(host);
        g.state.objects[host as usize].copy_kind = CopyKind::Token;
        g.set_copy_recipe(target, original);
        merge(&mut g, spell, host, top);
        // Use an unordered zone for the two-card departure. Ordering is
        // exercised separately through the interactive replacement path.
        let destination = if top {
            let second = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
            merge(&mut g, second, host, false);
            Zone::Hand
        } else {
            Zone::Graveyard
        };
        let before = g.snapshot();
        let world = funding::FundingState::from_game(&g, &payment_goal(p));
        let mut event = world.projected_event_game();
        event.transform_permanent(target);
        assert_eq!(original.turn_face(), Some(Card::HillGiant));
        let changed = world.after_projected_event(&event);
        event.move_object(host, destination);
        let committed = event.object_view(host);
        assert_eq!(committed.card, Card::HillGiant);
        assert_eq!(committed.copy_recipe, Some(original));
        assert!(
            changed.cost_departures(&[target], destination, &mut |next| {
                let predicted = CharacteristicQuery::in_world(next).object_view(host);
                assert_eq!(predicted.reference, committed.reference);
                assert_eq!(predicted.card, committed.card);
                assert_eq!(predicted.copy_recipe, committed.copy_recipe);
                assert!(predicted.is_token() && predicted.has_subtype("Cat"));
                true
            })
        );
        assert_eq!(g.snapshot(), before);
    }
}

#[test]
fn an_expired_layer_cannot_restore_an_earlier_token_face_on_a_later_payment() {
    use rustmage_core::engine::characteristic_query::CharacteristicQuery;
    let front = Card::from_name("Bear Cub").unwrap();
    let rules = fixture_rules::activate(&[(front, &HOST)]);
    rules.pair_faces(front, Card::HillGiant);
    let p = Player::P1;
    let (mut g, host, _) = seed(p);
    let source = put(&mut g, p, "Forest", Zone::Battlefield);
    let target = g.object_ref(host);
    let link = g.object_ref(source);
    g.state.objects[host as usize].copy_kind = CopyKind::Token;
    g.set_copy_recipe(
        target,
        CopyRecipe::new(front).with_creature_form("Cat", 0, (2, 4)),
    );
    g.apply_temporary_copy(
        target,
        CopyRecipe::new(Card::GrizzlyBears),
        temporary_copy::CopyDeadline::WhileSource { source: link },
    );
    let before = g.snapshot();
    let mut committed = g.clone();
    committed.move_object(source, Zone::Graveyard);
    committed.prune_source_bound_copies();
    committed.transform_permanent(target);
    committed.move_object(host, Zone::Graveyard);
    let actual = committed.object_view(host);
    assert_eq!(actual.card, Card::HillGiant);
    let world = funding::FundingState::from_game(&g, &payment_goal(p));
    assert!(
        world.cost_departures(&[link], Zone::Graveyard, &mut |uncovered| {
            let mut event = uncovered.projected_event_game();
            assert_eq!(event.object_view(host).card, front);
            assert!(event.temporary_copy_view(target).is_none());
            event.transform_permanent(target);
            let changed = uncovered.after_projected_event(&event);
            changed.cost_departures(&[target], Zone::Graveyard, &mut |next| {
                let preview = CharacteristicQuery::in_world(next).object_view(host);
                assert_eq!(preview.copy_recipe, actual.copy_recipe);
                assert_eq!(preview.card, actual.card);
                assert_eq!(preview.reference, actual.reference);
                assert!(preview.is_token() && preview.has_subtype("Cat"));
                true
            })
        })
    );
    assert_eq!(g.snapshot(), before);
}

#[test]
fn ending_a_linked_copy_uses_the_current_top_component_for_token_status_in_both_worlds() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    for top in [false, true] {
        let (mut g, host, spell) = seed(p);
        let source = put(&mut g, p, "Forest", Zone::Battlefield);
        let original = CopyRecipe::new(g.state.objects[host as usize].card).with_creature_form(
            "Cat",
            0,
            (2, 4),
        );
        g.state.objects[host as usize].copy_kind = CopyKind::Token;
        g.set_copy_recipe(g.object_ref(host), original);
        g.apply_temporary_copy(
            g.object_ref(host),
            CopyRecipe::new(Card::HillGiant),
            CopyDeadline::WhileSource {
                source: g.object_ref(source),
            },
        );
        merge(&mut g, spell, host, top);
        let before = g.snapshot();
        let predicted = projected_sacrifice(&g, p, source, host);
        assert_eq!(before, g.snapshot());
        g.move_object(source, Zone::Graveyard);
        g.prune_source_bound_copies();
        let live = g.object_view(host);
        assert_eq!(predicted.reference, live.reference);
        assert_eq!(predicted.copy_recipe, live.copy_recipe);
        for view in [live, predicted] {
            assert_eq!(view.zone, Zone::Battlefield);
            assert_eq!(view.is_token(), !top);
            assert_eq!(view.has_subtype("Cat"), !top);
            assert!(!view.has_subtype("Giant"));
        }
    }
}

#[test]
fn blink_separates_every_component_and_does_not_return_a_token() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &BLINK)]);
    let p = Player::P0;
    for (token, top) in [(false, true), (true, true), (true, false)] {
        let (mut g, host, first) = seed(p);
        if token {
            g.state.objects[host as usize].copy_kind = CopyKind::Token;
            let copy = CopyRecipe::new(g.state.objects[host as usize].card);
            g.set_copy_recipe(g.object_ref(host), copy);
        }
        merge(&mut g, first, host, top);
        let second = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, second, host, false);
        let old = g.object_ref(host);
        assert_eq!(g.object_view(host).is_token(), token && !top);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(host)));
        passes(&mut g);
        let mut order = vec![first, second];
        if !token {
            order.push(host);
        }
        order_departure(&mut g, p, Zone::Exile, &order);
        settle(&mut g);
        assert_ne!(old, g.object_ref(host));
        assert_eq!(
            g.object_view(host).zone,
            if token {
                Zone::Outside
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(g.object_view(first).zone, Zone::Battlefield);
        assert_eq!(g.object_view(second).zone, Zone::Battlefield);
        assert!(g.observe(p).merged_permanents.is_empty());
        assert!(g.observe(p).merge_departure_orders.is_empty());
    }
}

#[test]
fn copied_activated_abilities_have_distinct_slots_and_a_fresh_mutation_count() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &COPY)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    twice(&mut g, p, host, first);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    settle(&mut g);
    let token = g
        .state
        .objects
        .iter()
        .position(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap() as CardId;
    assert_eq!(stats(&g, token), (4, 3));
    assert_eq!(g.object_view(token).name, "Grizzly Bears");
    let observed = g.observe(p).inherited_abilities;
    for id in [host, token] {
        let slots: Vec<_> = observed
            .iter()
            .filter(|ability| ability.source == g.object_ref(id))
            .map(|a| a.slot)
            .collect();
        assert_eq!(slots.len(), 2);
        assert_ne!(slots[0], slots[1]);
    }
    let announce = |g: &Game, id| {
        g.legal_actions().into_iter().find(|action| matches!(action, Action::AnnounceInheritedAbility { source, .. } if source.card == id))
    };
    assert!(announce(&g, token).is_none(), "new copy is summoning sick");
    for (id, amount) in [(host, 2), (token, 0)] {
        g.state.objects[id as usize].summoning_sick = false;
        let action = announce(&g, id).unwrap();
        super::choices_common::branch(&mut g, action);
        pay(&mut g);
        assert!(g.object_view(id).tapped);
        assert!(announce(&g, id).is_none());
        let life = g.state.players[0].life;
        settle(&mut g);
        assert_eq!(g.state.players[0].life, life + amount);
    }
}

#[test]
fn projected_costs_split_all_physical_cards_once_and_retain_their_identities() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let before = g.snapshot();
    let world = FundingState::from_game(&g, &goal);
    assert!(
        !world.cost_departures(&[g.object_ref(first)], Zone::Hand, &mut |_| panic!(
            "component is not a separate cost object"
        ))
    );
    for destination in [Zone::Hand, Zone::Graveyard, Zone::Exile, Zone::Library] {
        assert!(
            world.cost_departures(&[g.object_ref(host)], destination, &mut |next| {
                for id in [host, first, second] {
                    let projected = next.object(id);
                    let card = if id == host {
                        Card::from_name("Bear Cub").unwrap()
                    } else {
                        Card::GrizzlyBears
                    };
                    assert_eq!(
                        (projected.zone, projected.card, projected.owner),
                        (destination, card, p)
                    );
                    assert_eq!(
                        next.reference(id).generation,
                        g.object_ref(id).generation + 1
                    );
                    assert!(next.stored_recipe(id).is_none());
                    assert!(next.resources.iter().any(|r| r.id == id
                        && r.object.generation == next.reference(id).generation
                        && r.object.card == card));
                }
                assert_eq!(
                    next.creatures_died(),
                    u64::from(destination == Zone::Graveyard)
                );
                true
            })
        );
    }
    assert_eq!(before, g.snapshot());
}

#[test]
fn face_down_top_masks_all_lower_abilities_without_disclosing_the_physical_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let host = put(&mut root, p, "Hill Giant", Zone::Library);
    let entry = root.manifest_entry(root.object_ref(host), p).unwrap();
    root.stage_entries(vec![entry], None);
    assert!(!root.advance_entries());
    root.give_priority();
    let old = root.object_ref(host);
    for top in [false, true] {
        let mut g = root.clone();
        let card = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, card, host, top);
        assert_eq!(g.object_ref(host), old);
        let physical = |viewer: Player| {
            g.observe(viewer).merged_permanents[0]
                .components
                .iter()
                .find(|part| part.object == old)
                .unwrap()
                .card
        };
        assert_eq!(physical(p), Some(Card::from_name("Hill Giant").unwrap()));
        assert_eq!(physical(p.other()), None);
        assert_eq!(g.is_face_down(old), !top);
        if top {
            assert_eq!(g.state.stack.len(), 1);
            assert_eq!(g.object_view(host).name, "Grizzly Bears");
            assert!(g.keywords(host).contains(Keywords::FLYING));
            settle(&mut g);
        } else {
            assert!(g.state.stack.is_empty());
            assert_eq!(stats(&g, host), (2, 2));
            assert!(!g.keywords(host).contains(Keywords::FLYING));
            assert!(g.turn_manifest_face_up(old, p));
            assert!(g.keywords(host).contains(Keywords::FLYING));
            assert_eq!(g.object_view(host).name, "Hill Giant");
            assert_eq!(stats(&g, host), (3, 3));
            assert!(
                g.observe(p.other()).merged_permanents[0]
                    .components
                    .iter()
                    .all(|part| !part.face_down && part.card.is_some())
            );
        }
    }
}

#[test]
fn hidden_merge_stays_masked_when_a_source_changes_during_a_payment() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P1;
    for apply_before in [true, false] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Forest", Zone::Battlefield);
        let later = put(&mut g, p, "Island", Zone::Battlefield);
        let host = put(&mut g, p, "Bear Cub", Zone::Library);
        let entry = g.manifest_entry(g.object_ref(host), p).unwrap();
        g.stage_entries(vec![entry], None);
        assert!(!g.advance_entries());
        g.give_priority();
        let target = g.object_ref(host);
        let grant = |g: &mut Game, source| {
            g.apply_temporary_copy(
                target,
                CopyRecipe::new(Card::HillGiant),
                CopyDeadline::WhileSource {
                    source: g.object_ref(source),
                },
            )
        };
        if apply_before {
            grant(&mut g, source);
        }
        let spell = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, spell, host, false);
        if !apply_before {
            grant(&mut g, source);
        }
        grant(&mut g, later);
        let masked = g.object_view(host);
        let predicted = projected_sacrifice(&g, p, later, host);
        g.move_object(later, Zone::Graveyard);
        g.prune_source_bound_copies();
        for view in [predicted, g.object_view(host)] {
            assert_eq!(view.card, masked.card);
            assert_eq!(view.name, "");
            assert!(view.copy_recipe.is_none());
            assert_eq!((view.power, view.toughness), (2, 2));
            assert!(!view.keywords.contains(Keywords::FLYING));
        }
        assert!(g.turn_manifest_face_up(target, p));
        assert_eq!(g.object_view(host).name, "Hill Giant");
        assert_eq!(g.keywords(host).contains(Keywords::FLYING), apply_before);
        g.move_object(source, Zone::Graveyard);
        g.prune_source_bound_copies();
        assert_eq!(g.object_view(host).name, "Bear Cub");
        assert!(g.keywords(host).contains(Keywords::FLYING));
    }
}

#[test]
fn merged_characteristics_obey_the_relative_timestamp_of_copy_effects() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MUTATOR),
        (Card::from_name("Bear Cub").unwrap(), &HOST),
    ]);
    let p = Player::P0;
    for top in [false, true] {
        let (mut g, host, first) = seed(p);
        let original = g.object_ref(host);
        let hill = Card::from_name("Hill Giant").unwrap();
        g.apply_temporary_copy(original, CopyRecipe::new(hill), CopyDeadline::EndOfTurn);
        merge(&mut g, first, host, top);
        settle(&mut g);
        assert!(!g.keywords(host).contains(Keywords::VIGILANCE));
        assert!(g.keywords(host).contains(Keywords::FLYING));
        assert_eq!(g.object_mana_value(host), if top { 2 } else { 4 });
        assert_eq!(g.object_view(host).has_subtype("Giant"), !top);
        assert_eq!(g.object_view(host).has_subtype("Bear"), top);
        assert!(g.expire_temporary_copies(true));
        assert_eq!(stats(&g, host), if top { (4, 3) } else { (1, 5) });
        assert!(g.keywords(host).contains(Keywords::VIGILANCE));
        assert!(g.keywords(host).contains(Keywords::FLYING));
        g.apply_temporary_copy(original, CopyRecipe::new(hill), CopyDeadline::EndOfTurn);
        assert_eq!(stats(&g, host), (3, 3));
        assert!(!g.keywords(host).contains(Keywords::FLYING));
        assert_eq!(g.mutation_count(original), 1);
        assert!(g.expire_temporary_copies(true));
        assert_eq!(
            g.object_view(host).name,
            if top { "Grizzly Bears" } else { "Bear Cub" }
        );
        assert!(g.keywords(host).contains(Keywords::FLYING));
        assert_eq!(g.object_ref(host), original);
    }
}

const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        rustmage_core::cards::authored::one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const CARD_REPLACEMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpponentGraveyardCards),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn copying_a_mutating_spell_produces_a_token_component_not_an_entry() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let lantern = Card::from_name("Soul-Guide Lantern").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &GROUND),
        (Card::Shock, &COPY_SPELL),
        (lantern, &CARD_REPLACEMENT),
    ]);
    let p = Player::P0;
    let (mut root, host, spell) = seed(p);
    announce_mutation(&mut root, spell, host, GREEN);
    let copy = spawn(&mut root, p, Card::Shock, Zone::Hand);
    cast(&mut root, copy, Some(Target::Spell(spell)));
    passes(&mut root);
    let copied = root.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_eq!(copied.cast.unwrap().method, CastMethod::Mutate);
    let token = copied.source.unwrap().object.card;
    // A copied mutating spell still makes a token if it has to enter
    // normally. Projecting entry must agree with the fallback resolution.
    let landing = root.entry_move(token, Zone::Battlefield, false);
    let preview = FundingState::from_game(&root, &payment_goal(p))
        .preview_entry_view(&landing)
        .unwrap();
    let mut fallback = root.clone();
    fallback.move_object(host, Zone::Graveyard);
    passes(&mut fallback);
    let entered = fallback.object_view(token);
    assert!(entered.is_token());
    assert_eq!(preview.reference, entered.reference);
    assert_eq!(preview.is_token(), entered.is_token());
    assert_eq!(preview.copy_recipe, entered.copy_recipe);
    passes(&mut root);
    super::choices_common::branch(&mut root, Action::ChooseMutationPlacement { on_top: true });
    assert!(root.object_view(host).is_token());
    assert_eq!(root.mutation_count(root.object_ref(host)), 1);
    passes(&mut root);
    for token_top in [true, false] {
        let mut g = root.clone();
        act(
            &mut g,
            Action::ChooseMutationPlacement { on_top: !token_top },
        );
        assert_eq!(g.object_view(host).is_token(), token_top);
        assert_eq!(g.mutation_count(g.object_ref(host)), 2);
        assert_eq!(
            g.observe(p).merged_permanents[0]
                .components
                .iter()
                .filter(|p| p.token)
                .count(),
            1
        );
        spawn(&mut g, p.other(), lantern, Zone::Battlefield);
        // A replacement limited to cards never suppresses a token death, but
        // the actual cards follow it even beneath a token component (731.3e).
        let goal = FundingGoal {
            actor: p,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        let world = FundingState::from_game(&g, &goal);
        assert!(
            world.cost_departures(&[g.object_ref(host)], Zone::Graveyard, &mut |next| {
                assert_eq!(next.object(host).zone, Zone::Exile);
                assert_eq!(next.object(spell).zone, Zone::Exile);
                assert_eq!(next.creatures_died(), u64::from(token_top));
                true
            })
        );
        let destroy = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, destroy, Some(Target::Card(host)));
        passes(&mut g);
        order_departure(&mut g, p, Zone::Exile, &[host, spell]);
        settle(&mut g);
        for id in [host, spell] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(g.object_view(token).zone, Zone::Outside);
        assert!(g.state.free_tokens.contains(&token));
        assert_eq!(g.state.nontoken_creatures_died_this_turn, 0);
        assert_eq!(g.creatures_died(), u64::from(token_top));
    }
}

const REDUCE: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::CreatureWithKeyword(Keywords::MUTATE),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const WATCH_MUTATE: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, REDUCE)],
    }],
    extras: &CardExtras {
        cost_reductions: &[REDUCE],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreatureWithKeyword(Keywords::MUTATE),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureMutates,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        },
    ],
    ..CardRules::EMPTY
};
#[test]
fn casting_with_the_keyword_is_not_the_same_event_as_successfully_merging() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &GROUND),
        (Card::HillGiant, &WATCH_MUTATE),
    ]);
    let p = Player::P0;
    for alternative in [false, true] {
        let (mut g, host, card) = seed(p);
        let other = put(&mut g, p, "Bear Cub", Zone::Hand);
        spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
        reject(&mut g, Action::AnnounceCast { card: other });
        if alternative {
            announce_mutation(&mut g, card, host, GREEN);
        } else {
            cast(&mut g, card, None);
        }
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(g.state.players[0].life, 22);
        if alternative {
            passes(&mut g);
            act(&mut g, Action::ChooseMutationPlacement { on_top: false });
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].life, if alternative { 25 } else { 22 });
        assert_eq!(g.mutation_count(g.object_ref(host)), u64::from(alternative));
    }
}

#[test]
fn double_faced_component_turns_but_the_merged_permanent_and_its_copy_are_single_faced() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    let p = Player::P1;
    let front = Card::from_name("Bear Cub").unwrap();
    const BACK: CardRules = CardRules {
        effect: Effect::Creature(3, 6),
        keywords: Keywords::LIFELINK,
        ..CardRules::EMPTY
    };
    let rules = fixture_rules::activate(&[
        (front, &HOST),
        (Card::HillGiant, &BACK),
        (Card::GrizzlyBears, &GROUND),
        (Card::Divination, &COPY),
    ]);
    rules.pair_faces(front, Card::HillGiant);
    for top in [true, false] {
        let (mut g, host, first) = seed(p);
        merge(&mut g, first, host, top);
        let next = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, next, host, false);
        let target = g.object_ref(host);
        assert!(g.can_transform_permanent(target));
        g.transform_permanent(target);
        assert_eq!(g.object_ref(host), target);
        assert!(!g.is_transformed(host));
        assert!(g.keywords(host).contains(Keywords::LIFELINK));
        assert!(!g.keywords(host).contains(Keywords::VIGILANCE));
        assert_eq!(stats(&g, host), if top { (4, 3) } else { (3, 6) });
        let view = g.observe(p.other());
        let merged = view
            .objects
            .iter()
            .find(|object| object.id == host)
            .unwrap();
        assert_eq!(
            merged.card,
            if top {
                Card::GrizzlyBears
            } else {
                Card::HillGiant
            }
        );
        assert!(merged.face.is_none());
        // A departing or phased-out creature is copied from this view.
        // The underlying component still needs both faces for transforming.
        assert_eq!(merged.copy_recipe, Some(g.copiable_recipe(target)));
        assert!(g.can_transform_permanent(target));
        assert_eq!(
            view.merged_permanents[0]
                .components
                .iter()
                .find(|part| part.object == target)
                .unwrap()
                .card,
            Some(Card::HillGiant)
        );
        let copy = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, copy, Some(Target::Card(host)));
        settle(&mut g);
        let token = g
            .state
            .objects
            .iter()
            .position(|o| o.zone == Zone::Battlefield && o.is_token())
            .unwrap() as CardId;
        assert!(!g.can_transform_permanent(g.object_ref(token)));
        assert_eq!(stats(&g, token), stats(&g, host));
        g.transform_permanent(target);
        assert!(g.keywords(host).contains(Keywords::VIGILANCE));
        assert!(g.keywords(token).contains(Keywords::LIFELINK));
    }
}

#[test]
fn payment_return_remembers_the_merged_model_before_any_component_departs() {
    let front = Card::from_name("Bear Cub").unwrap();
    let rules = fixture_rules::activate(&[(front, &HOST), (Card::GrizzlyBears, &GROUND)]);
    rules.pair_faces(front, Card::HillGiant);
    let p = Player::P0;
    let (mut g, host, spell) = seed(p);
    merge(&mut g, spell, host, false);
    let target = g.object_ref(host);
    g.transform_permanent(target);
    let model = g.copiable_recipe(target);
    g.register_next_entry_copy(target, 1);
    let other = put(&mut g, p, "Savannah Lions", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        source: target,
        ability_origin: None,
        exiled: g.object_ref(other),
        return_zone: Zone::Battlefield,
    });
    let before = g.snapshot();
    let predicted = projected_sacrifice(&g, p, host, other);
    assert_eq!(predicted.zone, Zone::Exile);
    let mut branch = g.clone();
    let murder = put(&mut branch, p, "Murder", Zone::Hand);
    cast(&mut branch, murder, Some(Target::Card(host)));
    passes(&mut branch);
    order_departure(&mut branch, p, Zone::Graveyard, &[host, spell]);
    settle(&mut branch);
    let returned = branch.object_view(other);
    assert_eq!(g.snapshot(), before);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.card, Card::HillGiant);
    assert!(returned.face.is_none());
    let world = funding::FundingState::from_game(&g, &payment_goal(p));
    assert_eq!(entry_copies::blueprint_in_world(&world, host), model);
    assert_eq!(returned.copy_recipe, Some(model));
}

#[test]
fn combat_copy_uses_the_single_face_of_a_departed_merged_dealer() {
    let front = Card::from_name("Bear Cub").unwrap();
    let rules = fixture_rules::activate(&[(front, &HOST), (Card::GrizzlyBears, &GROUND)]);
    rules.pair_faces(front, Card::HillGiant);
    let p = Player::P0;
    let (mut g, host, spell) = seed(p);
    put(&mut g, p, "Impostor Syndrome", Zone::Battlefield);
    merge(&mut g, spell, host, false);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(host),
        target: Target::Player(p.other()),
        combat: true,
        amount: 1,
        preventable: true,
    }]);
    g.advance_replacements(false);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    g.transform_permanent(g.object_ref(host));
    assert_eq!(g.object_view(host).card, Card::HillGiant);
    let removal = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(host)));
    passes(&mut g);
    order_departure(&mut g, p, Zone::Graveyard, &[host, spell]);
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    let token = g
        .observe(p)
        .objects
        .into_iter()
        .find(|v| v.zone == Zone::Battlefield && v.is_token())
        .unwrap();
    assert_eq!(token.card, Card::HillGiant);
    assert!(token.face.is_none());
    assert!(!g.can_transform_permanent(token.reference));
    assert_eq!(g.mutation_count(token.reference), 0);
}

#[test]
fn a_token_host_cannot_reveal_which_physical_card_went_on_top() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &TOP)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    g.state.objects[host as usize].copy_kind = CopyKind::Token;
    g.set_copy_recipe(
        g.object_ref(host),
        CopyRecipe::new(g.state.objects[host as usize].card),
    );
    let second = twice(&mut g, p, host, first);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    passes(&mut g);
    let mut other = g.clone();
    order_departure(&mut g, p, Zone::Library, &[first, second]);
    order_departure(&mut other, p, Zone::Library, &[second, first]);
    assert_eq!(g.top_library_card(p), Some(first));
    assert_eq!(other.top_library_card(p), Some(second));
    assert_eq!(
        serde_json::to_value(g.observe(p.other())).unwrap(),
        serde_json::to_value(other.observe(p.other())).unwrap()
    );
}

#[test]
fn public_bounce_remembers_every_hand_arrival_but_not_a_later_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    let spell = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    settle(&mut g);
    for id in [host, first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(id)));
    }
    g.move_object(second, Zone::Library);
    g.move_object(second, Zone::Hand);
    assert!(
        !g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(second))
    );
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(first))
    );
}

#[test]
fn only_a_concealed_top_dies_face_down_and_all_remaining_cards_return_separately() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    for top in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Yarus, Roar of the Old Gods", Zone::Battlefield);
        let host = put(&mut g, p, "Hill Giant", Zone::Library);
        let entry = g.manifest_entry(g.object_ref(host), p).unwrap();
        g.stage_entries(vec![entry], None);
        assert!(!g.advance_entries());
        g.give_priority();
        let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, first, host, top);
        let murder = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, murder, Some(Target::Card(host)));
        passes(&mut g);
        order_departure(&mut g, p, Zone::Graveyard, &[first, host]);
        assert_eq!(g.state.stack.len(), usize::from(!top));
        if top {
            continue;
        }
        let mut stale = g.clone();
        stale.move_object(host, Zone::Exile);
        stale.move_object(host, Zone::Graveyard);
        resolve_return(&mut stale);
        assert_eq!(stale.object_view(host).zone, Zone::Graveyard);
        assert_eq!(stale.object_view(first).zone, Zone::Battlefield);
        assert!(!stale.is_face_down(stale.object_ref(first)));
        resolve_return(&mut g);
        for (id, name) in [(host, "Hill Giant"), (first, "Grizzly Bears")] {
            assert_eq!(g.object_view(id).zone, Zone::Battlefield);
            assert_eq!(g.object_view(id).name, name);
            assert!(!g.is_face_down(g.object_ref(id)));
        }
    }
}

#[test]
fn the_retained_copy_activation_remains_usable_from_beneath_a_new_top() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Likeness Looter", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let giant = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let source = g.object_ref(host);
    for (target, x, action) in [
        (
            bear,
            2,
            Action::AnnounceActivate {
                card: host,
                ability: 1,
                counter_payment: Counters::default(),
            },
        ),
        (giant, 4, Action::AnnounceRetainedCopyAbility { source }),
    ] {
        super::choices_common::branch(&mut g, action);
        act(&mut g, Action::ChooseX { value: x });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(host).name, g.object_view(target).name);
        if target == bear {
            let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
            merge(&mut g, first, host, true);
            assert_eq!(g.object_view(host).name, "Grizzly Bears");
            assert!(g.keywords(host).contains(Keywords::FLYING));
        }
    }
    assert_eq!(g.object_ref(host), source);
    assert_eq!(g.mutation_count(source), 1);
}

#[test]
fn a_modified_spell_copy_contributes_its_exceptions_in_the_chosen_position() {
    const MODIFIED: CardRules = CardRules {
        effect: Effect::Spell(
            rustmage_core::cards::authored::one(TargetRule::Spell),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions {
                    remove_legendary: true,
                    add_keywords: Keywords::VIGILANCE,
                    ..CopyExceptions::NONE
                },
            }],
        ),
        ..CardRules::EMPTY
    };
    let legend = Card::from_name("Squee, Dubious Monarch").unwrap();
    let _rules = fixture_rules::activate(&[(legend, &GROUND), (Card::Shock, &MODIFIED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut g, p, legend, Zone::Hand);
    announce_mutation(&mut g, spell, host, GREEN);
    let copy = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, copy, Some(Target::Spell(spell)));
    passes(&mut g);
    passes(&mut g);
    act(&mut g, Action::ChooseMutationPlacement { on_top: true });
    assert_eq!(g.object_view(host).name, legend.name());
    assert!(!g.object_view(host).is_legendary());
    assert!(g.keywords(host).contains(Keywords::VIGILANCE));
    passes(&mut g);
    for on_top in [true, false] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseMutationPlacement { on_top });
        assert_eq!(branch.object_view(host).is_legendary(), on_top);
        assert!(branch.keywords(host).contains(Keywords::VIGILANCE));
    }
}

#[test]
fn earthbend_returns_each_live_card_tapped_after_the_permanent_dies() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let cub = put(&mut g, p, "Badgermole Cub", Zone::Hand);
    cast(&mut g, cub, None);
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    settle(&mut g);
    let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    merge(&mut g, first, land, false);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(land)));
    passes(&mut g);
    order_departure(&mut g, p, Zone::Graveyard, &[land, first]);
    let mut stale = g.clone();
    stale.move_object(land, Zone::Exile);
    resolve_return(&mut stale);
    assert_eq!(stale.object_view(land).zone, Zone::Exile);
    assert_eq!(stale.object_view(first).zone, Zone::Battlefield);
    assert!(stale.object_view(first).tapped);
    resolve_return(&mut g);
    for id in [land, first] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert!(g.object_view(id).tapped);
    }
    assert_eq!(g.object_view(land).counters.get(CounterKind::PlusOne), 0);
}

#[test]
fn declined_delayed_payment_follows_both_results_even_when_the_anchor_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    let (mut g, host, first) = seed(p);
    merge(&mut g, first, host, true);
    g.state.objects[host as usize].controller = p.other();
    let koya = put(&mut g, p, "Koya, Death from Above", Zone::Hand);
    cast(&mut g, koya, None);
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    passes(&mut g);
    order_departure(&mut g, p, Zone::Exile, &[host, first]);
    settle(&mut g);
    for leave in [false, true] {
        let mut branch = g.clone();
        if leave {
            branch.move_object(host, Zone::Hand);
        }
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        passes(&mut branch);
        if branch
            .legal_actions()
            .contains(&Action::DeclineResolutionMana)
        {
            super::choices_common::branch(&mut branch, Action::DeclineResolutionMana);
        }
        while matches!(branch.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut branch, |a| {
                matches!(a, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut branch);
        assert_eq!(
            branch.object_view(host).zone,
            if leave { Zone::Hand } else { Zone::Battlefield }
        );
        assert_eq!(branch.object_view(first).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(first).controller, p);
    }
}

#[test]
fn a_lower_subtype_ability_survives_on_the_merged_creature_and_its_copy() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &COPY)]);
    let p = Player::P0;
    for (name, old_type) in [("Stonework Packbeast", "Beast"), ("Tajuru Paragon", "Elf")] {
        let mut g = scenario(p);
        let host = put(&mut g, p, name, Zone::Battlefield);
        assert!(g.has_subtype(host, old_type));
        let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, first, host, true);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(host)));
        settle(&mut g);
        let copy = g
            .state
            .objects
            .iter()
            .position(|o| o.zone == Zone::Battlefield && o.is_token())
            .unwrap() as CardId;
        for id in [host, copy] {
            assert!(g.has_subtype(id, "Bear"));
            assert!(!g.has_subtype(id, old_type));
            for role in ["Cleric", "Rogue", "Warrior", "Wizard"] {
                assert!(g.has_subtype(id, role), "{name} should retain {role}");
            }
        }
    }
}

#[test]
fn a_merged_death_applies_the_return_modification_to_each_separate_entrant() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hellcat, Undying Vigilante", Zone::Library);
    let entry = g.manifest_entry(g.object_ref(host), p).unwrap();
    g.stage_entries(vec![entry], None);
    assert!(!g.advance_entries());
    g.give_priority();
    let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    merge(&mut g, first, host, false);
    assert!(g.turn_manifest_face_up(g.object_ref(host), p));
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(host)));
    passes(&mut g);
    order_departure(&mut g, p, Zone::Graveyard, &[first, host]);
    assert_eq!(g.state.stack.len(), 1);
    resolve_return(&mut g);
    for id in [host, first] {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
        assert!(g.keywords(id).contains(Keywords::HASTE));
        assert!(!g.printed_abilities_available(id));
    }
    assert!(!g.keywords(first).contains(Keywords::MUTATE));
}

#[test]
fn only_the_mutating_route_checks_target_discounts_and_taxes() {
    const TAX: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OpposingSpellTaxPerControlledKeywordCreature {
                    keyword: Keywords::FLYING,
                    generic: 2,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::HillGiant, &TAX)]);
    let p = Player::P0;
    let (mut base, host, card) = seed(p);
    let mut discount = base.clone();
    put(&mut discount, p, "Killian, Ink Duelist", Zone::Battlefield);
    discount.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    assert!(
        !discount
            .legal_actions()
            .iter()
            .any(|a| matches!(a,Action::Cast{card:id,..} if *id==card))
    );
    announce_mutation(&mut discount, card, host, GREEN);
    assert_eq!(discount.state.players[0].mana, [0; 6]);
    base.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    let mut hinata = base.clone();
    put(
        &mut hinata,
        p.other(),
        "Hinata, Dawn-Crowned",
        Zone::Battlefield,
    );
    reject(
        &mut hinata,
        announcement(card, GREEN, PaidCastOrigin::Ordinary),
    );
    cast(&mut hinata, card, None);
    settle(&mut hinata);
    assert_eq!(hinata.object_view(card).zone, Zone::Battlefield);
    let flying = put(&mut base, p, "Serra Angel", Zone::Battlefield);
    base.state.objects[flying as usize].controller = p.other();
    put(&mut base, p.other(), "Hill Giant", Zone::Battlefield);
    let mut funded = base.clone();
    act(
        &mut base,
        announcement(card, GREEN, PaidCastOrigin::Ordinary),
    );
    reject(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(flying),
        },
    );
    act(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    pay(&mut base);
    funded.state.players[0].mana[5] += 2;
    announce_mutation(&mut funded, card, flying, GREEN);
    assert_eq!(funded.state.players[0].mana, [0; 6]);
}

#[test]
fn the_payer_orders_a_merged_exile_cost_even_on_the_opposing_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Feldon's Cane", Zone::Battlefield);
    let aura = put(&mut g, p, "Zoetic Glyph", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    merge(&mut g, first, host, false);
    g.state.active = p.other();
    g.state.priority = p;
    let action = Action::AnnounceActivate {
        card: host,
        ability: 0,
        counter_payment: Counters::default(),
    };
    super::choices_common::branch(&mut g, action);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    order_departure(&mut g, p, Zone::Exile, &[first, host]);
    for id in [host, first] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn a_hidden_components_viewers_survive_control_changes_and_a_later_visible_top() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    for top in [false, true] {
        let mut g = scenario(p);
        let host = put(&mut g, p, "Hill Giant", Zone::Library);
        let reference = g.object_ref(host);
        let entry = g.manifest_entry(reference, p).unwrap();
        g.stage_entries(vec![entry], None);
        assert!(!g.advance_entries());
        g.give_priority();
        let reference = g.object_ref(host);
        let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, first, host, top);
        let view = |g: &Game| {
            g.observe(p.other()).merged_permanents[0]
                .components
                .iter()
                .find(|row| row.object == reference)
                .unwrap()
                .card
        };
        assert_eq!(view(&g), None);
        if !top {
            let mut look = g.clone();
            let rule = put(&mut look, p.other(), "Found Footage", Zone::Battlefield);
            look.remember_opposing_face_down_creatures();
            assert_eq!(view(&look), Some(Card::HillGiant));
            look.move_object(rule, Zone::Graveyard);
            assert_eq!(view(&look), Some(Card::HillGiant));
            assert_eq!(view(&g), None);
        }
        g.change_controller(reference, p.other());
        assert_eq!(view(&g), Some(Card::HillGiant));
        g.change_controller(reference, p);
        assert_eq!(view(&g), Some(Card::HillGiant));
        let another = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, another, host, true);
        assert_eq!(view(&g), Some(Card::HillGiant));
    }
}

#[test]
fn one_attached_copy_follows_all_the_originals_until_its_source_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND)]);
    let p = Player::P0;
    let (mut g, host, first) = seed(p);
    let second = twice(&mut g, p, host, first);
    let recipient = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p, "Secret Invasion", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(recipient)));
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    passes(&mut g);
    order_departure(&mut g, p, Zone::Exile, &[second, host, first]);
    settle(&mut g);
    for id in [host, first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(recipient).name, "Grizzly Bears");
    assert_eq!(g.mutation_count(g.object_ref(recipient)), 0);
    assert_eq!(
        g.observe(p)
            .inherited_abilities
            .iter()
            .filter(|ability| ability.source.card == recipient)
            .count(),
        2
    );
    for stale in [false, true] {
        let mut branch = g.clone();
        if stale {
            branch.move_object(host, Zone::Hand);
        }
        let spell = put(&mut branch, p, "Disenchant", Zone::Hand);
        cast(&mut branch, spell, Some(Target::Card(aura)));
        resolve_return(&mut branch);
        assert_eq!(branch.object_view(recipient).name, "Hill Giant");
        assert_eq!(
            branch.object_view(host).zone,
            if stale { Zone::Hand } else { Zone::Battlefield }
        );
        for id in [first, second] {
            assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn merging_preserves_a_real_power_ability_but_cannot_restore_one_excluded_by_a_copy() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &GROUND), (Card::Divination, &COPY)]);
    let p = Player::P0;
    for fixed in [false, true] {
        let mut g = scenario(p);
        let host = if fixed {
            let mentor = put(&mut g, p, "Burrowguard Mentor", Zone::Graveyard);
            let source = put(&mut g, p, "Mimeoplasm, Revered One", Zone::Hand);
            act(&mut g, Action::AnnounceCast { card: source });
            act(&mut g, Action::ChooseX { value: 1 });
            pay(&mut g);
            passes(&mut g);
            let object = g.object_ref(mentor);
            act(&mut g, Action::ChooseEntryExile { object });
            settle(&mut g);
            assert_eq!(g.counter_count(source, CounterKind::PlusOne), 3);
            act(
                &mut g,
                Action::AnnounceActivate {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(mentor),
                },
            );
            pay(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, source), (3, 3));
            source
        } else {
            put(&mut g, p, "Burrowguard Mentor", Zone::Battlefield)
        };
        let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, first, host, true);
        assert_eq!(stats(&g, host), if fixed { (7, 6) } else { (1, 1) });
        assert!(g.keywords(host).contains(Keywords::TRAMPLE));
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(host)));
        settle(&mut g);
        let token = g
            .state
            .objects
            .iter()
            .position(|o| o.zone == Zone::Battlefield && o.is_token())
            .unwrap() as CardId;
        assert_eq!(stats(&g, token), if fixed { (4, 3) } else { (2, 2) });
        assert_eq!(stats(&g, host), if fixed { (7, 6) } else { (2, 2) });
        let next = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        merge(&mut g, next, token, true);
        assert_eq!(stats(&g, token), if fixed { (4, 3) } else { (2, 2) });
    }
}

#[test]
fn an_entering_copy_uses_the_merged_top_and_copies_the_component_abilities_once() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P1;
    for top in [false, true] {
        let (mut g, host, first) = seed(p);
        put(&mut g, p, "Garruk's Uprising", Zone::Battlefield);
        merge(&mut g, first, host, top);
        settle(&mut g);
        let before = g.state.players[p.index()].life;
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        let mimic = put(&mut g, p, "Glasspool Mimic // Glasspool Shore", Zone::Hand);
        cast(&mut g, mimic, None);
        passes(&mut g);
        let action = Action::ChooseEntryCopy {
            object: Some(g.object_ref(host)),
        };
        super::choices_common::branch(&mut g, action);
        order_triggers(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(mimic).name,
            if top { "Grizzly Bears" } else { "Bear Cub" }
        );
        assert_eq!(stats(&g, mimic), if top { (4, 3) } else { (2, 2) });
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(top)
        );
        assert_eq!(g.state.players[p.index()].life, before + 5);
        assert_eq!(g.mutation_count(g.object_ref(mimic)), 0);
        assert!(g.keywords(mimic).contains(Keywords::FLYING));
        for kind in ["Bear", "Shapeshifter", "Rogue"] {
            assert!(g.has_subtype(mimic, kind));
        }
    }
}
