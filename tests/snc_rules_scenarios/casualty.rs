use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PRINTED_CASUALTY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Damage(1)],
    ),
    extras: &CardExtras {
        casualty: Some(CasualtySpec::Fixed(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose_casualty_cost(game: &mut Game, instance: u16) {
    let index = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Casualty(instance) && !row.paid)
        .expect("unpaid Casualty clause");
    act(
        game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
}

fn casualty_triggers(game: &Game, player: Player) -> usize {
    let view = game.observe(player);
    view.stack
        .iter()
        .chain(&view.waiting_triggers)
        .filter(|item| item.kind == StackKind::CasualtyCopy)
        .count()
}

#[test]
fn named_casualty_skips_irrelevant_permanents_before_the_only_payer() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &PRINTED_CASUALTY)]);
    let player = Player::P0;
    for n in [32, 256] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        for _ in 0..n {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let payer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseCasualty { pay: true });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut game);
        choose_casualty_cost(&mut game, 0);
        let object = game.object_ref(payer);
        reject(
            &mut game,
            Action::PayCasualty {
                object: ObjectRef {
                    generation: object.generation + 1,
                    ..object
                },
            },
        );
        let action = Action::PayCasualty { object };
        let mut indexed = game.clone();
        Game::limit_next_legality_check(8192 + 128 * n);
        act(&mut game, action.clone());
        assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
        Game::limit_next_legality_check(8192 + 128 * n);
        let menu = indexed.legal_action_space();
        assert!(!menu.manual_actions);
        let index = menu.choices.iter().position(|a| *a == action).unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}

#[test]
fn printed_casualty_is_optional_and_creates_one_separate_retargetable_copy() {
    let definition = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &PRINTED_CASUALTY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let payer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let too_small = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let original_target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let new_target = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let original = Target::Card(original_target);

    act(&mut game, Action::AnnounceCast { card: source });
    let view = game.observe(player);
    let grant = view.casualty_declarations[0].grant;
    assert!(grant.printed);
    assert_eq!(grant.minimum, 2);
    assert_eq!(grant.source, game.object_ref(source));
    assert!(
        game.observe(player.other())
            .casualty_declarations
            .is_empty()
    );

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseCasualty { pay: false });
    act(&mut decline, Action::ChooseTarget { target: original });
    pay(&mut decline);
    assert_eq!(casualty_triggers(&decline, player), 0);
    settle(&mut decline);
    assert_eq!(decline.object_view(original_target).damage, 1);
    assert_eq!(decline.object_view(new_target).damage, 0);
    assert_eq!(decline.object_view(payer).zone, Zone::Battlefield);

    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::ChooseTarget { target: original });
    pay(&mut game);
    choose_casualty_cost(&mut game, 0);
    for illegal in [too_small, new_target] {
        let object = game.object_ref(illegal);
        reject(&mut game, Action::PayCasualty { object });
    }
    let paid = Action::PayCasualty {
        object: game.object_ref(payer),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == paid)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, paid);
    assert_eq!(game.snapshot(), indexed.snapshot());

    assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    assert_eq!(casualty_triggers(&game, player), 1);
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::Retarget { .. }) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Retarget { player });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(new_target),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    assert!(game.state.stack.last().unwrap().is_copy);
    settle(&mut game);
    assert_eq!(game.object_view(original_target).damage, 1);
    assert_eq!(game.object_view(new_target).damage, 1);
    assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
}

#[test]
fn printed_and_granted_casualty_have_independent_power_thresholds() {
    let definition = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &PRINTED_CASUALTY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    put(
        &mut game,
        player,
        "Silverquill, the Disputant",
        Zone::Battlefield,
    );
    let large_payer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let small_payer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: source });
    let declarations = game.observe(player).casualty_declarations;
    assert_eq!(declarations.len(), 2);
    assert!(declarations[0].grant.printed);
    assert!(!declarations[1].grant.printed);
    assert_eq!(declarations[1].grant.minimum, 1);
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(&mut game, Action::ChooseCasualty { pay: true });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);

    for (instance, payer) in [(0, large_payer), (1, small_payer)] {
        choose_casualty_cost(&mut game, instance);
        let object = game.object_ref(payer);
        act(&mut game, Action::PayCasualty { object });
        assert_eq!(game.object_view(payer).zone, Zone::Graveyard);
    }
    assert_eq!(casualty_triggers(&game, player), 2);
}

const VARIABLE_CASUALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        casualty: Some(CasualtySpec::VariableNonlegendaryLoyalty),
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_PERMANENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn variable_casualty_has_its_own_x_and_starting_loyalty_is_copiable() {
    let definition = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let copy_spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (definition, &VARIABLE_CASUALTY),
        (copy_spell, &COPY_PERMANENT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Hand);
    let later_copy = spawn(&mut game, player, copy_spell, Zone::Hand);
    let payer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let small = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);

    act(&mut game, Action::AnnounceCast { card: source });
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::ChooseCasualty { pay: false });
    assert!(ordinary.x_choice().is_none());
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.counter_count(source, CounterKind::Loyalty), 4);

    act(&mut game, Action::ChooseCasualty { pay: true });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 3,
        }]
    );
    assert!(game.observe(player.other()).x_choice.is_none());
    reject(&mut game, Action::ChooseX { value: 4 });
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    pay(&mut zero);
    choose_casualty_cost(&mut zero, 0);
    let object = zero.object_ref(small);
    act(&mut zero, Action::PayCasualty { object });
    act(&mut zero, Action::Pass);
    act(&mut zero, Action::Pass);
    let copy = zero.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(
        copy.source_copy_recipe.as_ref().unwrap().starting_loyalty,
        Some(0)
    );
    settle(&mut zero);
    assert!(!zero.observe(player).objects.iter().any(|object| {
        object.card == definition && object.is_token() && object.zone == Zone::Battlefield
    }));

    act(&mut game, Action::ChooseX { value: 2 });
    let declared = game.observe(player);
    assert_eq!(declared.casualty_declarations[0].x, Some(2));
    assert_eq!(declared.announcing.unwrap().x, None);
    pay(&mut game);
    choose_casualty_cost(&mut game, 0);
    let too_small = game.object_ref(small);
    reject(&mut game, Action::PayCasualty { object: too_small });
    let valid = game.object_ref(payer);
    act(&mut game, Action::PayCasualty { object: valid });
    assert_eq!(casualty_triggers(&game, player), 1);
    let original = game.state.stack.iter().find(|item| {
        item.kind == StackKind::Spell && item.source.is_some_and(|spell| spell.id == source)
    });
    assert_eq!(original.unwrap().mana_value(), 3);
    assert_eq!(original.unwrap().x, None);
    settle(&mut game);
    assert!(game.object_view(source).is_legendary());
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    let casualty_token = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.card == definition && object.is_token())
        .unwrap();
    assert!(!casualty_token.is_legendary());
    assert_eq!(casualty_token.counters.loyalty, 2);
    assert_eq!(
        casualty_token.copy_recipe.unwrap().starting_loyalty,
        Some(2)
    );

    game.pay_counters(casualty_token.id, &Counters::of(CounterKind::Loyalty, 1));
    cast(&mut game, later_copy, Some(Target::Card(casualty_token.id)));
    settle(&mut game);
    let mut loyalties = game
        .observe(player)
        .objects
        .iter()
        .filter(|object| object.card == definition && object.is_token())
        .map(|object| {
            assert!(!object.is_legendary());
            object.counters.loyalty
        })
        .collect::<Vec<_>>();
    loyalties.sort_unstable();
    assert_eq!(loyalties, [1, 2]);
}
