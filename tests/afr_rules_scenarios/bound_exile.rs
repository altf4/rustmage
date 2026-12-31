//! Per-card draw replacement piles, warded from both viewers, and one mass exile.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const DEPLOY_EXILED_LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[Instruction::PutTargetPlayersExiledLandsOntoBattlefield],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exiled_land_selection_scales_with_public_lands_and_unrelated_hidden_exile() {
    let spell = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DEPLOY_EXILED_LANDS)]);
    let player = Player::P0;
    for width in [128, 256, 512] {
        let mut game = scenario(player);
        let mut public = Vec::new();
        let mut hidden = Vec::new();
        for _ in 0..width {
            let land = spawn(&mut game, player.other(), Card::Forest, Zone::Exile);
            public.push(game.object_ref(land));
            let secret = spawn(&mut game, player.other(), Card::Island, Zone::Exile);
            let secret = game.object_ref(secret);
            game.remember_face_down_exile(secret, 0, None);
            hidden.push(secret);
        }
        let source = spawn(&mut game, player, spell, Zone::Hand);
        cast(&mut game, source, Some(Target::Player(player.other())));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        // A full observation includes the visible object views and the legal menu.
        Game::limit_next_legality_check(144 * width + 4096);
        let observation = game
            .check_work(|| game.observe(player))
            .expect("linear observation");
        let offered = observation.milled_choice.unwrap();
        assert_eq!(offered.candidates, public);
        assert_eq!(offered.milled, public);
        assert!(game.observe(player.other()).milled_choice.is_none());
        reject(&mut game, Action::SelectMilled { object: hidden[0] });

        let legal_budget = 32 * width + 1024;
        let chosen: Vec<_> = public.iter().rev().take(17).copied().collect();
        let mut branch = game.clone();
        for object in &chosen {
            Game::limit_next_legality_check(legal_budget);
            assert_eq!(
                branch.apply(player, Action::SelectMilled { object: *object }),
                Ok(()),
                "linear exact selection with {width} public and {width} hidden cards"
            );
        }
        // The allowance measures the legality check within apply. The subsequent
        // transaction writes the entrants and their triggers through shared storage.
        Game::limit_next_legality_check(legal_budget);
        assert_eq!(
            branch.apply(player, Action::FinishMilledSelection),
            Ok(()),
            "linear finish validation with {width} public and {width} hidden cards"
        );
        for land in chosen {
            let row = branch.object_view(land.card);
            assert_eq!(row.zone, Zone::Battlefield);
            assert_eq!((row.owner, row.controller), (player.other(), player));
        }
        assert!(hidden.iter().all(|&object| branch.exiled_face_down(object)));
    }
}

#[test]
fn recovering_an_exiled_land_leaves_its_suspend_trigger_on_the_stack() {
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DEPLOY_EXILED_LANDS)]);
    let chooser = Player::P0;
    let owner = chooser.other();
    let mut game = scenario(owner);
    let island = spawn(&mut game, chooser, Card::Island, Zone::Battlefield);
    let recovery = spawn(&mut game, chooser, spell, Zone::Hand);
    let taigam = put(&mut game, owner, "Taigam, Master Opportunist", Zone::Hand);
    cast(&mut game, taigam, None);
    settle(&mut game);
    let land = put(&mut game, owner, "Branch of Vitu-Ghazi", Zone::Hand);
    announce_hand_disguise(&mut game, land);
    pay(&mut game);
    settle(&mut game);

    let suspended = game.observe(owner).suspend_cards.unwrap();
    assert_eq!(suspended.len(), 1);
    let exiled = suspended[0];
    assert_eq!(game.object_view(exiled.card).name(), "Branch of Vitu-Ghazi");
    assert!(!game.exiled_face_down(exiled));
    assert_eq!(game.counter_count(exiled.card, CounterKind::Time), 4);
    for _ in 0..64 {
        if game.state.active == owner && game.state.step == Step::Upkeep {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_eq!((game.state.active, game.state.step), (owner, Step::Upkeep));
    let tick = game.state.stack.last().unwrap();
    assert_eq!(tick.kind, StackKind::SuspendTick);
    assert_eq!(tick.source_identity().unwrap().0, exiled);
    let tick = tick.id;

    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(chooser));
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, recovery, Some(Target::Player(owner)));
    passes(&mut game);
    let view = game.observe(chooser).milled_choice.unwrap();
    assert_eq!(view.candidates, [exiled]);

    let mut left_exiled = game.clone();
    act(&mut left_exiled, Action::FinishMilledSelection);
    settle(&mut left_exiled);
    assert_eq!(left_exiled.counter_count(exiled.card, CounterKind::Time), 3);

    branch(&mut game, Action::SelectMilled { object: exiled });
    let land = game.object_view(exiled.card);
    assert_eq!(
        (land.zone, land.owner, land.controller),
        (Zone::Battlefield, owner, chooser)
    );
    assert_ne!(land.reference, exiled);
    let pending = game
        .state
        .stack
        .last()
        .expect("the independent suspend tick remains on the stack");
    assert_eq!((pending.id, pending.kind), (tick, StackKind::SuspendTick));
    assert_eq!(pending.source_identity().unwrap().0, exiled);
    settle(&mut game);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_ref(exiled.card), land.reference);
    assert_eq!(game.counter_count(exiled.card, CounterKind::Time), 0);
}

const EXILE_HIGH_POWER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileCreaturesUntilSourceLeaves { minimum_power: 5 },
    ])],
    ..CardRules::EMPTY
};

#[test]
fn creature_exile_until_source_leaves_uses_current_power_without_targeting() {
    let artifact = Card::from_name("Manalith").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_HIGH_POWER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, artifact, Zone::Hand);
    let at_cutoff = put(&mut game, player, "Baneslayer Angel", Zone::Battlefield);
    let above_cutoff = put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Battlefield,
    );
    let below_cutoff = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);

    let mut source_left = game.clone();
    source_left.move_object(source, Zone::Graveyard);
    settle(&mut source_left);
    assert!(source_left.on_battlefield(at_cutoff));
    assert!(source_left.on_battlefield(above_cutoff));

    settle(&mut game);
    assert_eq!(game.object_view(at_cutoff).zone, Zone::Exile);
    assert_eq!(game.object_view(above_cutoff).zone, Zone::Exile);
    assert!(game.on_battlefield(below_cutoff));
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    for (id, player) in [(at_cutoff, player), (above_cutoff, player.other())] {
        assert!(game.on_battlefield(id));
        assert_eq!(game.object_view(id).controller, player);
    }
}

const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        colored: [0, 0, 1, 0, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const ARCHFIEND: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 3, 0, 0, 0],
                ..ABILITY.cost
            },
            program: &[Instruction::draw(7)],
            ..ABILITY
        },
        ActivatedAbility {
            program: &[
                Instruction::ReturnLinkedExileToHandRememberCount,
                Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
const SPHERE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                kinds: 1 | 64,
                maximum: AmountValue::SourceCounterQuantity(CounterKind::Void),
            },
        ],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::ChosenX(CounterKind::Void),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn commit(g: &mut Game, card: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
}
fn branch(g: &mut Game, action: Action) {
    let snap = g.snapshot();
    let mut i = g.clone();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    i.apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(i.snapshot(), g.snapshot());
    i.restore(&snap).unwrap();
    act(&mut i, action);
    assert_eq!(i.snapshot(), g.snapshot());
}
#[test]
fn each_draw_chooses_one_source_and_only_the_exact_activated_pile_returns_to_its_owners() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ARCHFIEND),
        (Card::GrizzlyBears, &ARCHFIEND),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let fiend = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let fiend_ref = g.object_ref(fiend);
        let other_ref = g.object_ref(second);
        let top = g.state.players[p.index()]
            .library
            .iter()
            .rev()
            .copied()
            .take(7)
            .collect::<Vec<_>>();
        commit(&mut g, fiend, 0);
        passes(&mut g);
        for index in 0..7 {
            let offers = g.observe(p.other()).draw_replacement.unwrap();
            assert!(
                offers.face_down_exile_sources.contains(&fiend_ref)
                    && offers.face_down_exile_sources.contains(&other_ref)
            );
            let action = Action::ChooseFaceDownDrawExile {
                source: if index % 2 == 0 { fiend_ref } else { other_ref },
            };
            if index == 0 {
                branch(&mut g, action);
            } else {
                act(&mut g, action);
            }
        }
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        for v in [p, p.other()] {
            let obs = g.observe(v);
            assert_eq!(
                obs.face_down_exile_links
                    .iter()
                    .filter(|r| r.source == fiend_ref)
                    .count(),
                4
            );
            assert_eq!(obs.face_down_exile_links.len(), 7);
            assert!(obs.linked_exile.is_empty());
            assert!(obs.exile_permissions.is_empty());
            assert!(obs.objects.iter().all(|o| !top.contains(&o.id)));
        }
        commit(&mut g, fiend, 1);
        g.move_object(fiend, Zone::Exile);
        g.move_object(fiend, Zone::Battlefield);
        passes(&mut g);
        assert_eq!(g.state.players[p.index()].life, 16);
        assert_eq!(g.hand_count(p), 4);
        for (i, id) in top.iter().enumerate() {
            assert_eq!(
                g.object_view(*id).zone,
                if i % 2 == 0 { Zone::Hand } else { Zone::Exile }
            );
        }
        commit(&mut g, fiend, 1);
        passes(&mut g);
        assert_eq!(g.state.players[p.index()].life, 16);
        assert_eq!(g.observe(p).face_down_exile_links.len(), 3);
    }
}
#[test]
fn an_empty_library_draw_is_replaced_seven_times_if_the_player_has_two_choices() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &ARCHFIEND),
        (Card::GrizzlyBears, &ARCHFIEND),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let fiend = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let ids = g.state.players[p.index()].library.clone();
    for id in ids {
        g.move_object(id, Zone::Graveyard);
    }
    commit(&mut g, fiend, 0);
    passes(&mut g);
    let source = g.object_ref(fiend);
    for _ in 0..7 {
        act(&mut g, Action::ChooseFaceDownDrawExile { source });
    }
    assert!(g.state.pending == Pending::Priority && g.outcome().is_none());
    assert!(g.observe(p).face_down_exile_links.is_empty());
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}
#[test]
fn exile_sweep_samples_counters_on_resolution_or_the_exact_departure_and_moves_both_graveyards() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &SPHERE)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let other = p.other();
        let sphere = put(&mut g, p, "Short Bow", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: sphere });
        act(&mut g, Action::ChooseX { value: 2 });
        pay(&mut g);
        passes(&mut g);
        assert_eq!(g.counter_count(sphere, CounterKind::Void), 2);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let small = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let enemy = put(&mut g, other, "Bear Cub", Zone::Graveyard);
        let walker = put(
            &mut g,
            other,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
        let big = put(&mut g, other, "Hill Giant", Zone::Graveyard);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let spell = put(&mut g, p, "Opt", Zone::Graveyard);
        g.begin_step(Step::Upkeep);
        g.give_priority();
        g.prepare_triggers();
        let mut live = g.clone();
        g.add_counter(sphere, CounterKind::Void, 1);
        g.move_object(sphere, Zone::Hand);
        g.move_object(sphere, Zone::Battlefield);
        assert_eq!(g.counter_count(sphere, CounterKind::Void), 0);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        for id in [bear, small, enemy, walker] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(g.object_view(sphere).zone, Zone::Battlefield);
        assert_eq!(g.object_view(big).zone, Zone::Graveyard);
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        passes(&mut live);
        assert_eq!(live.object_view(sphere).zone, Zone::Exile);
        assert_eq!(live.object_view(walker).zone, Zone::Battlefield);
        assert_eq!(live.object_view(small).zone, Zone::Exile);
    }
}
