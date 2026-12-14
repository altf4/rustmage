use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const fn grave_class(predicate: &'static TargetPredicate) -> TargetRule {
    TargetRule::Filtered {
        base: &GRAVE_CREATURE,
        predicate,
    }
}
const TWO_ROLES: TargetPlan = TargetPlan::Groups(&[
    TargetSpec::one(GRAVE_CREATURE),
    TargetSpec {
        min: 0,
        max: 1,
        rule: TargetRule::Union(&[
            grave_class(&TargetPredicate::Subtype("Cleric")),
            grave_class(&TargetPredicate::Subtype("Rogue")),
            grave_class(&TargetPredicate::Subtype("Warrior")),
            grave_class(&TargetPredicate::Subtype("Wizard")),
        ]),
    },
]);
const DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const PARTY_RETURN: CardRules = CardRules {
    effect: Effect::Spell(TWO_ROLES, &[Instruction::ReturnAllTargetsToBattlefield]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ENTRY_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::Kinds(1),
            other: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const GRAVE_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::Exile],
    ),
    ..CardRules::EMPTY
};
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn replay(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let prior = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(actor, branch.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&prior).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}
fn zone(game: &Game, id: CardId) -> Zone {
    game.state.objects[id as usize].zone
}

#[test]
fn party_return_requires_a_creature_allows_a_second_class_and_returns_one_batch() {
    let p = Player::P0;
    let spell = Card::from_name("Blood on the Snow").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PARTY_RETURN), (observer, &ENTRY_OBSERVER)]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    // A single changeling fills one party role when paying for the spell.
    put(&mut game, p, "Mistwalker", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 3];
    let source = spawn(&mut game, p, spell, Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: source });
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let second_bear = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let changeling = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let kindred = put(&mut game, p, "Nameless Inversion", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Mistwalker", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, Action::FinishTargets);
    reject(&mut game, target(kindred));
    reject(&mut game, target(foreign));
    replay(&mut game, target(bear));
    reject(&mut game, target(second_bear));
    reject(&mut game, target(kindred));
    reject(&mut game, target(foreign));
    let mut one = game.clone();
    replay(&mut one, Action::FinishTargets);
    pay(&mut one);
    settle(&mut one);
    assert_eq!(zone(&one, bear), Zone::Battlefield);
    assert_eq!(zone(&one, changeling), Zone::Graveyard);
    replay(&mut game, target(changeling));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(zone(&game, bear), Zone::Battlefield);
    assert_eq!(zone(&game, changeling), Zone::Battlefield);
    assert_eq!(game.state.players[p.index()].life, 21);
}

#[test]
fn independent_graveyard_target_occurrences_can_reuse_a_card_or_lose_either_target() {
    let p = Player::P0;
    let spell = Card::from_name("Blood on the Snow").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &PARTY_RETURN),
        (observer, &ENTRY_OBSERVER),
        (Card::Shock, &GRAVE_EXILE),
    ]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    let source = spawn(&mut game, p, spell, Zone::Hand);
    let first = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let second = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let response = spawn(&mut game, p.other(), Card::Shock, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    replay(&mut game, target(first));
    let mut same = game.clone();
    replay(&mut same, target(first));
    pay(&mut same);
    assert_eq!(same.state.stack.last().unwrap().targets.len(), 2);
    let mut all_lost = same.clone();
    act(&mut all_lost, Action::Pass);
    cast(&mut all_lost, response, Some(Target::Card(first)));
    settle(&mut all_lost);
    assert_eq!(zone(&all_lost, first), Zone::Exile);
    assert_eq!(all_lost.state.players[p.index()].life, 20);
    settle(&mut same);
    assert_eq!(same.state.objects[first as usize].generation, 1);
    assert_eq!(same.state.players[p.index()].life, 21);
    assert_eq!(zone(&same, second), Zone::Graveyard);
    replay(&mut game, target(second));
    pay(&mut game);
    for (lost, survivor) in [(first, second), (second, first)] {
        let mut branch = game.clone();
        act(&mut branch, Action::Pass);
        cast(&mut branch, response, Some(Target::Card(lost)));
        settle(&mut branch);
        assert_eq!(zone(&branch, lost), Zone::Exile);
        assert_eq!(zone(&branch, survivor), Zone::Battlefield);
        assert_eq!(branch.state.players[p.index()].life, 21);
    }
}

const MIXED_ZONE_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                kinds: 1 | 64,
                maximum: AmountValue::Fixed(3),
            },
        ],
    ),
    ..CardRules::EMPTY
};
const EXILE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsExiledFromBattlefieldOrGraveyard,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_exile_event_includes_both_graveyards_and_the_battlefield_observer_itself() {
    let p = Player::P0;
    let opt = Card::from_name("Opt").unwrap();
    let observer = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &MIXED_ZONE_EXILE), (observer, &EXILE_OBSERVER)]);
    let mut game = scenario(p);
    let walker = put(&mut game, p, "Tyvar, Jubilant Brawler", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    let watcher = spawn(&mut game, p, observer, Zone::Battlefield);
    let other_creature = put(&mut game, p.other(), "Mistwalker", Zone::Battlefield);
    let own_dead = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let other_dead = put(
        &mut game,
        p.other(),
        "Tyvar, Jubilant Brawler",
        Zone::Graveyard,
    );
    let expensive = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let expensive_dead = put(&mut game, p, "Kaito, Dancing Shadow", Zone::Graveyard);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    let instant = spawn(&mut game, p.other(), Card::Shock, Zone::Graveyard);
    let held = put(&mut game, p.other(), "Mistwalker", Zone::Hand);
    let source = spawn(&mut game, p, opt, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    for id in [walker, watcher, other_creature, own_dead, other_dead] {
        assert_eq!(zone(&game, id), Zone::Exile);
    }
    assert_eq!(zone(&game, expensive), Zone::Battlefield);
    assert_eq!(zone(&game, expensive_dead), Zone::Graveyard);
    assert_eq!(zone(&game, land), Zone::Battlefield);
    assert_eq!(zone(&game, instant), Zone::Graveyard);
    assert_eq!(zone(&game, held), Zone::Hand);
    assert_eq!(zone(&game, source), Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].life, 21);
}

const DISTINCT_GRAVES: TargetRule = TargetRule::Grouped {
    base: &GRAVE_CREATURE,
    constraint: TargetGroupConstraint::DistinctManaValues,
};
const fn distinct_targets(min: u16) -> TargetPlan {
    TargetPlan::Single(TargetSpec {
        min,
        max: usize::MAX,
        rule: TargetRule::ManaValueAtMost {
            base: &DISTINCT_GRAVES,
            amount: AmountValue::ChosenX,
            maximum: None,
        },
    })
}
const AWAKEN: CardRules = CardRules {
    effect: Effect::Spell(distinct_targets(0), &[Instruction::ReturnToBattlefield]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const UNEXILE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::FaceUpExiledCard {
            owner: CastRelation::You,
        }),
        &[Instruction::PutExileTargetsIntoGraveyards],
    ),
    ..CardRules::EMPTY
};
fn pass_twice(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn zero_x_allows_no_target_or_a_single_zero_mana_creature() {
    let p = Player::P1;
    let awakening = Card::from_name("Exsanguinate").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(awakening, &AWAKEN), (observer, &ENTRY_OBSERVER)]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    let first = put(&mut game, p, "Marketback Walker", Zone::Graveyard);
    let another = put(&mut game, p, "Marketback Walker", Zone::Graveyard);
    let one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let source = spawn(&mut game, p, awakening, Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: source });
    reject(&mut game, Action::ChooseX { value: 1 });
    replay(&mut game, Action::ChooseX { value: 0 });
    reject(&mut game, target(one));
    let mut empty = game.clone();
    replay(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.state.objects[first as usize].generation, 0);
    assert_eq!(empty.state.players[p.index()].life, 20);

    replay(&mut game, target(first));
    reject(&mut game, target(first));
    reject(&mut game, target(another));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    // A returned Walker enters without counters and dies to state-based actions.
    pass_twice(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut game);
    assert_eq!(zone(&game, first), Zone::Graveyard);
    assert_eq!(game.state.objects[first as usize].generation, 2);
    assert_eq!(game.state.objects[another as usize].generation, 0);
    assert_eq!(game.state.players[p.index()].life, 21);
}

#[test]
fn x_is_an_individual_ceiling_and_only_surviving_original_graveyard_targets_return() {
    let p = Player::P0;
    let opt = Card::from_name("Opt").unwrap();
    let awakening = Card::from_name("Exsanguinate").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (awakening, &AWAKEN),
        (observer, &ENTRY_OBSERVER),
        (Card::Shock, &GRAVE_EXILE),
        (opt, &UNEXILE),
    ]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    let first = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let repeated_value = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let third = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let over = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Mistwalker", Zone::Graveyard);
    let source = spawn(&mut game, p, awakening, Zone::Hand);
    let exile = spawn(&mut game, p.other(), Card::Shock, Zone::Hand);
    let restore = spawn(&mut game, p, opt, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    replay(&mut game, Action::ChooseX { value: 3 });
    reject(&mut game, target(over));
    reject(&mut game, target(other));
    act(&mut game, target(first));
    replay(&mut game, target(second));
    reject(&mut game, target(repeated_value));
    replay(&mut game, target(third));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(3));
    let mut interrupted = game.clone();
    settle(&mut game);
    for id in [first, second, third] {
        assert_eq!(zone(&game, id), Zone::Battlefield);
    }
    assert_eq!(game.state.players[p.index()].life, 21);
    act(&mut interrupted, Action::Pass);
    cast(&mut interrupted, exile, Some(Target::Card(second)));
    pass_twice(&mut interrupted);
    cast(&mut interrupted, restore, Some(Target::Card(second)));
    pass_twice(&mut interrupted);
    assert_eq!(zone(&interrupted, second), Zone::Graveyard);
    assert_eq!(interrupted.state.objects[second as usize].generation, 2);
    settle(&mut interrupted);
    assert_eq!(zone(&interrupted, first), Zone::Battlefield);
    assert_eq!(zone(&interrupted, second), Zone::Graveyard);
    assert_eq!(zone(&interrupted, third), Zone::Battlefield);
    assert_eq!(interrupted.state.players[p.index()].life, 21);
}

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YourSpell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_copy_keeps_its_x_and_cannot_finish_new_targets_with_a_repeated_mana_value() {
    let p = Player::P0;
    let opt = Card::from_name("Opt").unwrap();
    let awakening = Card::from_name("Exsanguinate").unwrap();
    let _rules = fixture_rules::activate(&[(awakening, &AWAKEN), (opt, &COPY)]);
    let mut game = scenario(p);
    let one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let another_one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let two = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let another_two = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let three = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    let source = spawn(&mut game, p, awakening, Zone::Hand);
    let copier = spawn(&mut game, p, opt, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    act(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, target(one));
    act(&mut game, target(two));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    cast(&mut game, copier, Some(Target::Spell(source)));
    pass_twice(&mut game);
    let replace = |index, id| Action::SetStackTarget {
        index,
        target: Target::Card(id),
    };
    reject(&mut game, replace(1, three));
    replay(&mut game, replace(1, another_one));
    reject(&mut game, Action::FinishStackTargets);
    replay(&mut game, replace(1, another_two));
    act(&mut game, Action::FinishStackTargets);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    settle(&mut game);
    for id in [one, two, another_two] {
        assert_eq!(zone(&game, id), Zone::Battlefield);
    }
    assert_eq!(zone(&game, another_one), Zone::Graveyard);
    assert_eq!(zone(&game, three), Zone::Graveyard);
}

#[test]
fn projecting_a_required_group_uses_the_cheapest_distinct_mana_values() {
    const REQUIRED: CardRules = CardRules {
        effect: Effect::Spell(distinct_targets(2), &[Instruction::ReturnToBattlefield]),
        ..AWAKEN
    };
    let p = Player::P0;
    let awakening = Card::from_name("Exsanguinate").unwrap();
    let _rules = fixture_rules::activate(&[(awakening, &REQUIRED)]);
    let mut game = scenario(p);
    let source = spawn(&mut game, p, awakening, Zone::Hand);
    let one = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    let same = put(&mut game, p, "Llanowar Elves", Zone::Graveyard);
    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 3];
    reject(&mut game, Action::AnnounceCast { card: source });
    let three = put(&mut game, p, "Mistwalker", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: source });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 3,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    replay(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, target(one));
    reject(&mut game, target(same));
    reject(&mut game, Action::FinishTargets);
    act(&mut game, target(three));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(zone(&game, one), Zone::Battlefield);
    assert_eq!(zone(&game, same), Zone::Graveyard);
    assert_eq!(zone(&game, three), Zone::Battlefield);
}
