//! Live loyalty restrictions and exact simultaneous artifact exile.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SUN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlaneswalkerLoyaltyActivationsProhibited],
    }],
    ..CardRules::EMPTY
};
const ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    exhaust: false,
};
const LOYALTY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    sorcery: true,
    ..ACTIVATION
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[LOYALTY, ACTIVATION],
    ..CardRules::EMPTY
};
const NONWALKER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[LOYALTY],
    ..CardRules::EMPTY
};
const GRAVESTONE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            generic: 4,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::ExileSourceAndGraveyards(PlayerSet::Each),
            Instruction::draw(1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn live_global_restriction_only_removes_planeswalker_loyalty_activations() {
    let sun = Card::from_name("Arcane Signet").unwrap();
    let walker = Card::from_name("Jace, the Perfected Mind").unwrap();
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(sun, &SUN), (walker, &WALKER), (bear, &NONWALKER)]);

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let artifact = spawn(&mut game, player.other(), sun, Zone::Battlefield);
        let own_walker = spawn(&mut game, player, walker, Zone::Battlefield);
        let creature = spawn(&mut game, player, bear, Zone::Battlefield);
        game.add_counter(own_walker, CounterKind::Loyalty, 3);
        let observation = game.observe(player);
        assert!(
            observation
                .players
                .iter()
                .all(|seat| seat.planeswalker_loyalty_prohibited)
        );
        reject(&mut game, activate(own_walker, 0));
        assert!(game.legal_actions().contains(&activate(own_walker, 1)));
        assert!(game.legal_actions().contains(&activate(creature, 0)));
        game.move_object(artifact, Zone::Graveyard);
        assert!(game.legal_actions().contains(&activate(own_walker, 0)));
        assert!(
            game.observe(player)
                .players
                .iter()
                .all(|seat| !seat.planeswalker_loyalty_prohibited)
        );
    }
}

#[test]
fn graveyard_exile_uses_exact_source_and_draws_if_that_incarnation_has_left() {
    let gravestone = Card::from_name("Arcane Signet").unwrap();
    let _rules = fixture_rules::activate(&[(gravestone, &GRAVESTONE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, gravestone, Zone::Battlefield);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let count = game.state.players[player.index()].library.len();
    act(&mut game, activate(source, 0));
    pay(&mut game);
    let mut blinked = game.clone();
    blinked.move_object(source, Zone::Exile);
    blinked.move_object(source, Zone::Battlefield);

    settle(&mut game);
    settle(&mut blinked);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert_eq!(blinked.object_view(source).zone, Zone::Battlefield);
    for branch in [&game, &blinked] {
        assert_eq!(branch.object_view(own).zone, Zone::Exile);
        assert_eq!(branch.object_view(enemy).zone, Zone::Exile);
        assert_eq!(
            branch.state.players[player.index()].library.len(),
            count - 1
        );
    }
}

const HOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
        program: &[Instruction::Equip(EquipMode::Standard)],
        sorcery: true,
        ..ACTIVATION
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUnattachedFromPermanent,
        targets: TargetPlan::NONE,
        program: &[Instruction::destroy_permanent(Subject::Event)],
    }],
    ..CardRules::EMPTY
};

fn begin_equip(game: &mut Game, equipment: CardId, recipient: CardId) {
    act(game, activate(equipment, 0));
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn finish_detachment(game: &mut Game) {
    for _ in 0..40 {
        if game.state.pending == Pending::Priority
            && game.state.pending_triggers.is_empty()
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("attachment trigger did not finish");
}

#[test]
fn reequipping_and_departure_destroy_only_the_former_exact_permanent() {
    let equipment = Card::from_name("Colossus Hammer").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &HOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let hook = spawn(&mut game, player, equipment, Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    begin_equip(&mut game, hook, first);
    finish_detachment(&mut game);

    let mut leaving = game.clone();
    leaving.move_object(hook, Zone::Graveyard);
    assert_eq!(leaving.state.pending_triggers.len(), 1);
    finish_detachment(&mut leaving);
    assert_eq!(leaving.object_view(first).zone, Zone::Graveyard);
    assert_eq!(leaving.object_view(second).zone, Zone::Battlefield);

    let mut stale = game.clone();
    stale.move_object(first, Zone::Exile);
    stale.move_object(first, Zone::Battlefield);
    assert_eq!(stale.state.pending_triggers.len(), 1);
    finish_detachment(&mut stale);
    assert_eq!(stale.object_view(first).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(hook).attached_to, None);

    begin_equip(&mut game, hook, second);
    finish_detachment(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(
        game.object_view(hook).attached_to,
        Some(game.object_ref(second))
    );
}

#[test]
fn mass_exile_dispatches_only_exact_attachment_departure_observers_in_order() {
    let equipment = Card::from_name("Colossus Hammer").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &HOOK)]);
    let player = Player::P0;
    for (providers, width) in [(12, 48), (4, 48), (12, 96)] {
        let mut game = scenario(player);
        let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let former = game.object_ref(host);
        let hooks: Vec<_> = (0..providers)
            .map(|_| {
                let card = spawn(&mut game, player, equipment, Zone::Battlefield);
                let hook = game.object_ref(card);
                assert!(game.attach_equipment(hook, former));
                hook
            })
            .collect();
        let unrelated: Vec<_> = (0..width)
            .map(|_| {
                put(
                    &mut game,
                    player.other(),
                    "Grizzly Bears",
                    Zone::Battlefield,
                )
            })
            .collect();
        let sunfall = put(&mut game, player, "Sunfall", Zone::Hand);
        cast(&mut game, sunfall, None);
        Game::take_departure_observer_rows();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let work = Game::take_departure_observer_rows();

        assert_eq!(game.state.pending, Pending::OrderTriggers { player });
        let receipts: Vec<_> = game
            .state
            .ordering_triggers
            .iter()
            .map(|item| {
                (
                    item.source().unwrap().object,
                    item.event_object.as_ref().unwrap().object,
                )
            })
            .collect();
        assert_eq!(
            receipts,
            hooks.iter().map(|&hook| (hook, former)).collect::<Vec<_>>()
        );
        assert!(
            hooks
                .iter()
                .all(|hook| game.object_view(hook.card).attached_to.is_none())
        );
        assert_eq!(game.object_view(host).zone, Zone::Exile);
        assert!(
            unrelated
                .iter()
                .all(|&id| game.object_view(id).zone == Zone::Exile)
        );

        let bound = providers * 3 + width * 2;
        assert!(
            (1..bound).contains(&work),
            "{providers} attachments and {width} unrelated departures visited {work} observers, expected fewer than {bound}"
        );
    }
}

#[test]
fn a_mass_destruction_visits_each_exact_self_or_attachment_observer_once() {
    let player = Player::P0;
    for width in [16, 64] {
        let mut game = scenario(player);
        let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let former = game.object_ref(host);
        let mut expected = Vec::new();
        for _ in 0..8 {
            let crown = put(&mut game, player, "Transmogrant's Crown", Zone::Battlefield);
            let equipment = game.object_ref(crown);
            assert!(game.attach_equipment(equipment, former));
            expected.push((equipment, former));
        }
        for _ in 0..8 {
            let id = put(&mut game, player, "Servo Schematic", Zone::Battlefield);
            let source = game.object_ref(id);
            expected.push((source, source));
        }
        for _ in 0..width {
            put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
        }
        let spell = put(&mut game, player, "Planar Cleansing", Zone::Hand);
        cast(&mut game, spell, None);
        Game::take_departure_observer_rows();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let visits = Game::take_departure_observer_rows();
        let receipts = game
            .state
            .ordering_triggers
            .iter()
            .map(|item| {
                (
                    item.source().unwrap().object,
                    item.event_object.as_ref().unwrap().object,
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(receipts, expected);
        assert_eq!(visits, expected.len(), "with {width} unrelated departures");
    }
}

#[test]
fn a_simultaneous_source_and_host_departure_queues_one_exact_detachment() {
    let equipment = Card::from_name("Colossus Hammer").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &HOOK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let hook = spawn(&mut game, player, equipment, Zone::Battlefield);
    let source = game.object_ref(hook);
    let former = game.object_ref(host);
    assert!(game.attach_equipment(source, former));
    let spell = put(&mut game, player, "Planar Cleansing", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.object_view(host).zone, Zone::Graveyard);
    assert_eq!(game.object_view(hook).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.source().unwrap().object, source);
    assert_eq!(trigger.event_object.as_ref().unwrap().object, former);
    finish_detachment(&mut game);
    assert!(game.state.stack.is_empty());
}

const LIBRARY_EXTRA_TURN: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 2, 0, 0, 0, 0],
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::BattlefieldBottomLibrary,
        program: &[Instruction::ExtraTurn {
            power_up_prohibited: false,
        }],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

#[test]
fn battlefield_library_cost_moves_the_borrowed_source_before_the_extra_turn_ability_resolves() {
    let navigator = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(navigator, &LIBRARY_EXTRA_TURN)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, owner, navigator, Zone::Battlefield);
    let old = game.object_ref(source);
    let old_top = game.state.players[owner.index()].library.last().copied();
    game.record_control(old, player, None);
    game.refresh_controllers_after(None);
    let announce = activate(source, 0);
    assert_eq!(game.object_view(source).controller, player);
    assert!(!game.legal_actions().contains(&announce));
    game.state.objects[source as usize].summoning_sick = false;
    act(&mut game, announce);
    assert_eq!(game.object_ref(source), old);
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PayCosts { .. }))
        .expect("library-bottom activation can be paid");
    let index = game
        .legal_action_space()
        .choices
        .iter()
        .position(|candidate| candidate == &action)
        .expect("indexed activation payment");
    let mut indexed = game.clone();
    let revision = indexed.revision();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(source).zone, Zone::Library);
    assert_ne!(game.object_ref(source), old);
    let library = &game.state.players[owner.index()].library;
    assert_eq!(library.first(), Some(&source));
    assert_eq!(library.last().copied(), old_top);
    assert!(game.state.turn_schedule.is_none());
    settle(&mut game);
    let schedule = game.state.turn_schedule.as_ref().expect("extra turn");
    assert_eq!(schedule.pending.len(), 1);
    assert_eq!(schedule.pending[0].player, player);
}

const BISHOP_EXILE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE));
const LINKED_POWER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: BISHOP_EXILE,
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::Link(0))],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::permanent(0, TargetRelation::Any),
                predicate: &TargetPredicate::Subtype("Vampire"),
            })),
            program: &[Instruction::ModifyTargetsByLinkedExiledPower(0)],
        },
    ],
    activated: &[ActivatedAbility {
        targets: BISHOP_EXILE,
        program: &[Instruction::ExileTargetsLinkedToAbility(1)],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};

fn choose_card(game: &mut Game, id: CardId) {
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn linked_exiled_power_is_signed_current_power_of_only_the_associated_cards() {
    let bishop = Card::from_name("Vampire of the Dire Moon").unwrap();
    let _rules = fixture_rules::activate(&[(bishop, &LINKED_POWER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, bishop, Zone::Hand);
    let watcher = put(
        &mut game,
        player,
        "Yarok, the Desecrated",
        Zone::Battlefield,
    );
    let positive = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let negative = put(&mut game, opponent, "Loot, the Anomaly", Zone::Battlefield);
    let unrelated = put(&mut game, opponent, "Shivan Dragon", Zone::Battlefield);
    let beneficiary = put(&mut game, opponent, "Vampire Sovereign", Zone::Battlefield);
    let original = game.stats(beneficiary);
    game.add_counter(positive, CounterKind::PlusOne, 3);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for id in [positive, negative] {
        choose_card(&mut game, id);
    }
    settle(&mut game);
    for id in [positive, negative] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    game.move_object(watcher, Zone::Graveyard);
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == source),
    );
    choose_card(&mut game, unrelated);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);

    game.state.objects[source as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    choose_card(&mut game, beneficiary);

    let mut stale = game.clone();
    stale.move_object(positive, Zone::Graveyard);
    stale.move_object(positive, Zone::Exile);
    settle(&mut stale);
    assert_eq!(
        stale.stats(beneficiary),
        Stats {
            power: original.power - 2,
            toughness: original.toughness - 2
        }
    );

    let mut departed = game.clone();
    departed.move_object(source, Zone::Hand);
    settle(&mut departed);
    assert_eq!(departed.object_view(positive).zone, Zone::Battlefield);
    assert_eq!(departed.stats(beneficiary), original);

    settle(&mut game);
    assert_eq!(
        game.stats(beneficiary),
        Stats {
            power: original.power + 1,
            toughness: original.toughness + 1
        }
    );
}

#[test]
fn battlefield_library_cost_accepts_a_replacement_that_moves_the_exact_source_to_exile() {
    let navigator = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(navigator, &LIBRARY_EXTRA_TURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let unearthed = put(&mut game, player, "Scrapwork Rager", Zone::Graveyard);
    let model = spawn(&mut game, player, navigator, Zone::Battlefield);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    act(&mut game, activate(unearthed, 0));
    pay(&mut game);
    settle(&mut game);
    let incarnation = game.object_ref(unearthed);
    assert_eq!(game.object_view(unearthed).zone, Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: polymorph });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unearthed),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(model),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_ref(unearthed), incarnation);
    assert_eq!(game.object_view(unearthed).name, "Bear Cub");
    assert!(
        game.object_view(unearthed)
            .keywords
            .contains(Keywords::HASTE)
    );

    let library = game.state.players[player.index()].library.clone();
    act(&mut game, activate(unearthed, 0));
    let (index, action) = game
        .legal_action_space()
        .choices
        .into_iter()
        .enumerate()
        .find(|(_, action)| matches!(action, Action::PayCosts { .. }))
        .expect("replacement-modified activation payment");
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(unearthed).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].library, library);
    assert_ne!(game.object_ref(unearthed), incarnation);
    assert!(game.state.turn_schedule.is_none());
    settle(&mut game);
    let schedule = game.state.turn_schedule.as_ref().expect("extra turn");
    assert_eq!(schedule.pending[0].player, player);
}
