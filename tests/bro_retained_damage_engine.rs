//! CR 733.1 selectively keeps the already-settled results of a mana ability.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const RED: Mana = [0, 0, 0, 1, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

const fn mana(cost: ActivationCost, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost,
        program,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }
}

const PAINLAND: CardRules = CardRules {
    keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
    effect: Effect::Land,
    activated: &[mana(
        ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        &[
            Instruction::AddMana(ManaProduction::Fixed(RED)),
            Instruction::DamagePlayers(PlayerSet::Controller, 1),
        ],
    )],
    ..CardRules::EMPTY
};

const DEIFICATION_WITH_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::PlaneswalkerType),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ChosenPlaneswalkerDamageLoyaltyFloor,
            StaticAbilityFragment::LifeGainDouble,
        ],
    }],
    activated: &[mana(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
    )],
    ..CardRules::EMPTY
};

const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceAdditionalCardTypes(
            1 | 64 | BATTLE_KIND,
        )],
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn retaining_redirected_damage_keeps_the_original_counter_losses_and_lifelink() {
    let p = Player::P0;
    let land = Card::from_name("Hidden Cataract").unwrap();
    let floor = Card::from_name("Deification").unwrap();
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _scope = fixture_rules::activate(&[
        (land, &PAINLAND),
        (floor, &DEIFICATION_WITH_MANA),
        (walker, &WALKER),
    ]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, land, Zone::Battlefield);
    let walker = spawn(&mut game, p, walker, Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 1);
    game.add_counter(walker, CounterKind::Defense, 3);
    game.state.objects[walker as usize].growth.toughness = 5;
    let recipient = game.object_ref(walker);
    game.set_battle_protector(recipient, p.other());
    let aura = put(&mut game, p, "With Great Power . . .", Zone::Battlefield);
    game.state.objects[aura as usize].attached_to = Some(recipient);
    let floor = spawn(&mut game, p, floor, Zone::Hand);
    cast(&mut game, floor, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::PlaneswalkerType(
                PlaneswalkerType::from_name("Ajani").unwrap(),
            ),
        },
    );
    settle(&mut game);
    assert_eq!(game.loyalty_removed_by_damage(walker, 1), 0);
    let forest = put(&mut game, p, "Forest", Zone::Battlefield);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        p,
        spell,
    )));
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut game, activate(floor, COLORLESS));
    assert_eq!(game.loyalty_removed_by_damage(walker, 1), 1);
    assert!(game.keywords(source).contains(PAINLAND.keywords));
    act(&mut game, activate(source, RED));
    let assert_hit = |g: &Game, step: &str| {
        assert_eq!(g.object_ref(walker), recipient);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 0);
        assert_eq!(g.counter_count(walker, CounterKind::Defense), 2);
        assert_eq!(g.object_view(walker).damage, 1);
        assert!(
            g.state.objects[walker as usize].deathtouch_since_sba,
            "{step}"
        );
        assert!(g.state.objects[walker as usize].damaged_this_turn);
        assert_eq!(g.state.players[p.index()].life, 21);
        assert_eq!(g.state.players[p.index()].life_gained_this_turn, 1);
        assert!(!g.state.players[p.index()].noncombat_damage_this_turn);
        let history = g.state.permanent_damage_history.as_ref().unwrap();
        assert_eq!(history.len(), 1);
        assert!(history[0].was_creature);
        assert_eq!(history[0].view.recipient, recipient);
        assert_eq!(history[0].view.source, g.object_ref(source));
        assert_eq!(history[0].view.amount, 1);
    };
    assert_hit(&game, "during payment");
    // A third independent producer leaves an observable decision after the hit
    // is kept and before the next SBA can remove the zero-loyalty permanent.
    act(&mut game, Action::TapMana { card: forest });
    game.finish_cast_rollback(false);
    act(&mut game, Action::ChooseManaRollback { keep: false });
    assert_eq!(game.object_view(floor).zone, Zone::Battlefield);
    assert_eq!(game.loyalty_removed_by_damage(walker, 1), 0);

    for kind in [CounterKind::Loyalty, CounterKind::Defense] {
        let mut lacking = game.clone();
        let count = lacking.counter_count(walker, kind);
        lacking.pay_counters(walker, &Counters::of(kind, count));
        reject(&mut lacking, Action::ChooseManaRollback { keep: true });
    }
    let mut stale = game.clone();
    stale.move_object(walker, Zone::Exile);
    stale.move_object(walker, Zone::Battlefield);
    assert_ne!(stale.object_ref(walker), recipient);
    stale.add_counter(walker, CounterKind::Loyalty, 1);
    stale.add_counter(walker, CounterKind::Defense, 3);
    reject(&mut stale, Action::ChooseManaRollback { keep: true });

    // Copying new characteristics onto the same permanent cannot change
    // whether the retained hit marked damage, had deathtouch or hit a creature.
    let mut changed = game.clone();
    let blueprint = changed.copiable_recipe(changed.object_ref(forest));
    changed.apply_temporary_copy(recipient, blueprint, CopyDeadline::EndOfTurn);
    assert!(!changed.is_creature(walker));
    assert_eq!(changed.object_ref(walker), recipient);
    act(&mut changed, Action::ChooseManaRollback { keep: true });
    assert_hit(&changed, "retained after a type change");

    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    let keep = Action::ChooseManaRollback { keep: true };
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == keep)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, keep);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_hit(&game, "retained with floor restored");
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, Action::ChooseManaRollback { keep: false });
    assert_eq!(indexed.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(indexed.counter_count(walker, CounterKind::Defense), 3);
    assert_eq!(indexed.state.players[p.index()].life, 20);
    assert!(indexed.state.permanent_damage_history.is_none());
    act(&mut game, Action::ChooseManaRollback { keep: false });
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].mana, RED);
}
