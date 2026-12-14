use crate::support::*;
use rustmage::ManaRestrictionView;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const CHOICES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: BLUE,
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastKicked,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const fn observer(filter: CastFilter, program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program,
    }
}
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        observer(
            CastFilter::Kicked,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        observer(
            CastFilter::FirstKicked,
            &[Instruction::GainLife(PlayerSet::Controller, 10)],
        ),
    ],
    ..CardRules::EMPTY
};
const MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(2),
            quality: &ManaQuality {
                restriction: ManaRestriction::KickedSpell,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 3,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::HasKicker,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(3),
            destination: LibraryPickDestination::Hand,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::HasKicker,
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

fn order(game: &mut Game) {
    for _ in 0..8 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected repeated trigger ordering");
}

fn cast_shock(game: &mut Game, actor: Player, kicked: bool) -> CardId {
    let id = spawn(game, actor, Card::Shock, Zone::Hand);
    act(game, Action::AnnounceCast { card: id });
    act(game, Action::ChooseKicker { pay: kicked });
    pay(game);
    order(game);
    id
}

#[test]
fn the_kicked_cast_is_counted_once_even_if_countered_or_copied() {
    let p = Player::P0;
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOICES), (observer, &OBSERVER)]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    cast_shock(&mut game, p, false);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let spell = cast_shock(&mut game, p, true);
    assert_eq!(game.state.stack.len(), 4);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    let mut counter = game.clone();
    act(&mut counter, Action::Pass);
    let negate = put(&mut counter, p.other(), "Negate", Zone::Hand);
    announce(&mut counter, negate, &[Target::Spell(spell)]);
    settle(&mut counter);
    assert_eq!(counter.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(counter.state.players[p.index()].life, 34);

    let copier = put(&mut game, p, "See Double", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: copier });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().kicker,
        Some(true)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 34);
    cast_shock(&mut game, p, true);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 38);
    assert_eq!(
        game.state.players[p.other().index()]
            .turn_facts
            .kicked_casts,
        0
    );
}

#[test]
fn printed_kicker_filters_the_private_look_and_public_graveyard_independently_of_casts() {
    let p = Player::P0;
    let look = Card::from_name("Opt").unwrap();
    let recover = Card::from_name("Negate").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &CHOICES),
        (look, &LOOK),
        (recover, &RECOVER),
        (observer, &OBSERVER),
    ]);
    let mut game = scenario(p);
    let found = spawn(&mut game, p, Card::Shock, Zone::Library);
    let decoy = spawn(&mut game, p, observer, Zone::Library);
    let last = spawn(&mut game, p, Card::Forest, Zone::Library);
    let spell = spawn(&mut game, p, look, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.observe(p).library_selection.unwrap().candidates,
        vec![game.object_ref(found)]
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: decoy });
    reject(&mut game, Action::SelectLibrary { card: last });
    act(&mut game, Action::SelectLibrary { card: found });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    let paid = cast_shock(&mut game, p, false);
    settle(&mut game);
    let other = spawn(&mut game, p, observer, Zone::Graveyard);
    let spell = spawn(&mut game, p, recover, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(paid),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Hand);
}

#[test]
fn kicked_only_mana_funds_an_entire_kicked_spell_in_both_payment_worlds() {
    let p = Player::P0;
    let producer = Card::from_name("Short Bow").unwrap();
    let instant = Card::from_name("Think Twice").unwrap();
    let _rules = fixture_rules::activate(&[(instant, &CHOICES), (producer, &MANA)]);
    let mut root = scenario(p);
    let source = spawn(&mut root, p, producer, Zone::Battlefield);
    let card = spawn(&mut root, p, instant, Zone::Hand);
    let opt = put(&mut root, p, "Opt", Zone::Hand);
    root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    let colored = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 2, 0, 0, 0, 0],
    };
    let mut floated = root.clone();
    act(&mut floated, colored.clone());
    assert!(
        floated
            .observe(p)
            .mana_lots
            .iter()
            .any(|lot| lot.restriction == ManaRestrictionView::KickedSpell)
    );
    for (mut game, preloaded) in [(root, false), (floated, true)] {
        reject(&mut game, Action::AnnounceCast { card: opt });
        act(&mut game, Action::AnnounceCast { card });
        reject(&mut game, Action::ChooseKicker { pay: false });
        let saved = game.snapshot();
        let action = Action::ChooseKicker { pay: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|entry| *entry == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        if !preloaded {
            act(&mut game, colored.clone());
        }
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    }
}

const GECKO_PRICE: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::FirstKicked,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const GECKO_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, GECKO_PRICE)],
}];
const GECKO: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GECKO_GROUPS,
    extras: &CardExtras {
        cost_reductions: &[GECKO_PRICE],
        static_ability_groups: GECKO_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GENERIC_KICKER: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0; 6],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn each_provider_reduces_the_casters_first_kicked_total_even_on_the_other_turn() {
    let p = Player::P1;
    let provider = Card::from_name("Short Bow").unwrap();
    let spell = Card::from_name("Think Twice").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &GECKO), (spell, &GENERIC_KICKER)]);
    let mut game = scenario(p.other());
    act(&mut game, Action::Pass);
    let candidate = spawn(&mut game, p, spell, Zone::Hand);
    game.state.players[p.index()].mana = BLUE;
    spawn(&mut game, p, provider, Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: candidate });
    spawn(&mut game, p, provider, Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: candidate });
    reject(&mut game, Action::ChooseKicker { pay: false });
    act(&mut game, Action::ChooseKicker { pay: true });
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 0);
    assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    settle(&mut game);
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    let later = spawn(&mut game, p, spell, Zone::Hand);
    spawn(&mut game, p, provider, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: later });
    reject(&mut game, Action::ChooseKicker { pay: true });
    act(&mut game, Action::ChooseKicker { pay: false });
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    assert_eq!(
        game.state.players[p.other().index()]
            .turn_facts
            .kicked_casts,
        0
    );
}

#[test]
fn first_kick_is_consumed_before_a_provider_enters_and_becomes_available_next_turn() {
    let p = Player::P0;
    let provider = Card::from_name("Short Bow").unwrap();
    let spell = Card::from_name("Think Twice").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &GECKO), (spell, &GENERIC_KICKER)]);
    let mut game = scenario(p);
    let first = spawn(&mut game, p, spell, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: first });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    settle(&mut game);
    spawn(&mut game, p, provider, Zone::Battlefield);
    let next = spawn(&mut game, p, spell, Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    let mut old_turn = game.clone();
    act(&mut old_turn, Action::AnnounceCast { card: next });
    reject(&mut old_turn, Action::ChooseKicker { pay: true });
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 0);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::AnnounceCast { card: next });
    act(&mut game, Action::ChooseKicker { pay: true });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
}

const fn targeted_mode(text: &'static str, program: &'static [Instruction]) -> SpellMode {
    SpellMode {
        text,
        targets: one(TargetRule::Creature),
        program,
    }
}
const FIRST: Instruction = Instruction::GainLife(PlayerSet::Controller, 1);
const SECOND: Instruction = Instruction::GainLife(PlayerSet::Controller, 2);
const THIRD: Instruction = Instruction::GainLife(PlayerSet::Controller, 4);
const INSCRIPTION: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "None",
            targets: TargetPlan::NONE,
            program: &[],
        },
        targeted_mode("First", &[FIRST]),
        targeted_mode("Second", &[SECOND]),
        targeted_mode("First and second", &[FIRST, SECOND]),
        targeted_mode("Third", &[THIRD]),
        targeted_mode("First and third", &[FIRST, THIRD]),
        targeted_mode("Second and third", &[SECOND, THIRD]),
        targeted_mode("All", &[FIRST, SECOND, THIRD]),
    ]),
    mode_counts: Some(&[0, 1, 1, 2, 1, 2, 2, 3]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0; 6],
            generic: 3,
        }),
        unkicked_mode_count: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn every_mode_subset_carries_its_own_kicker_requirement_and_keeps_its_printed_order_on_copy() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Shock, &INSCRIPTION)]);
    let mut root = scenario(p);
    let target = spawn(&mut root, p, Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut root, p, Card::Shock, Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    for mode in 0u16..8 {
        let mut choice = root.clone();
        let action = Action::ChooseMode { mode };
        let index = choice
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = root.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut choice, action);
        assert_eq!(choice.snapshot(), indexed.snapshot());
        let unneeded = mode.count_ones() == 1;
        assert_eq!(
            choice
                .legal_actions()
                .contains(&Action::ChooseKicker { pay: false }),
            unneeded
        );
        for kicker in if unneeded {
            &[false, true][..]
        } else {
            &[true][..]
        } {
            let mut game = choice.clone();
            act(&mut game, Action::ChooseKicker { pay: *kicker });
            if mode != 0 {
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(target),
                    },
                );
            }
            assert_eq!(
                game.mana_payment_domain().unwrap().generic,
                if *kicker { 3 } else { 0 }
            );
            pay(&mut game);
            if mode == 5 {
                let copier = put(&mut game, p, "See Double", Zone::Hand);
                act(&mut game, Action::AnnounceCast { card: copier });
                act(&mut game, Action::ChooseMode { mode: 0 });
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Spell(spell),
                    },
                );
                pay(&mut game);
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                if matches!(game.state.pending, Pending::Retarget { .. }) {
                    act(&mut game, Action::FinishStackTargets);
                }
                let copy = game.state.stack.last().unwrap();
                assert!(copy.is_copy);
                assert_eq!(copy.mode, Some(mode));
                assert_eq!(copy.cast.unwrap().kicker, Some(true));
            }
            settle(&mut game);
            assert_eq!(
                game.state.players[p.index()].life,
                20 + i128::from(mode) * if mode == 5 { 2 } else { 1 }
            );
        }
    }
}

#[test]
fn a_kicked_zero_mode_spell_is_legal_without_targets_only_if_the_cost_can_be_paid() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Shock, &INSCRIPTION)]);
    let mut root = scenario(p);
    let spell = spawn(&mut root, p, Card::Shock, Zone::Hand);
    root.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut root, Action::AnnounceCast { card: spell });
    root.state.players[p.index()].mana[5] = 3;
    act(&mut root, Action::AnnounceCast { card: spell });
    for mode in 1..8 {
        reject(&mut root, Action::ChooseMode { mode });
    }
    act(&mut root, Action::ChooseMode { mode: 0 });
    reject(&mut root, Action::ChooseKicker { pay: false });
    act(&mut root, Action::ChooseKicker { pay: true });
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(root.state.players[p.index()].mana, [0; 6]);
    assert_eq!(root.state.players[p.index()].life, 20);
}

const VARIABLE: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[
            Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            },
            Instruction::AttachTargetEquipmentToEntering,
        ],
    }],
    extras: &CardExtras {
        kicker_x_minimum: Some(1),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const FREE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Permanent)],
    ),
    ..CardRules::EMPTY
};

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn variable_kicker_requires_a_positive_affordable_x_and_freezes_it_for_each_entering_spell_copy() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &VARIABLE)]);
    let mut game = scenario(p);
    let skydiver = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let dagger = put(&mut game, p.other(), "Spare Dagger", Zone::Battlefield);
    let bow = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let deck = put(
        &mut game,
        p.other(),
        "The Deck of Many Things",
        Zone::Battlefield,
    );
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 3];
    act(&mut game, Action::AnnounceCast { card: skydiver });
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::ChooseKicker { pay: false });
    reject(&mut ordinary, Action::ChooseX { value: 1 });
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(dagger).controller, p.other());
    act(&mut game, Action::ChooseKicker { pay: true });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 1,
            maximum: 2
        }]
    );
    reject(&mut game, Action::ChooseX { value: 0 });
    reject(&mut game, Action::ChooseX { value: 3 });
    let before = game.snapshot();
    let choose_x = Action::ChooseX { value: 2 };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choose_x)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, choose_x.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, choose_x);
    assert_eq!(indexed.snapshot(), game.snapshot());
    pay(&mut game);
    let cast_spell = game.state.stack.last().unwrap();
    assert_eq!(cast_spell.x, Some(2));
    assert_eq!(cast_spell.mana_value(), 2);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    let mut copy_branch = game.clone();
    copy_branch.state.players[p.index()].mana = [0, 2, 0, 0, 0, 2];
    let copier = put(&mut copy_branch, p, "See Double", Zone::Hand);
    act(&mut copy_branch, Action::AnnounceCast { card: copier });
    act(&mut copy_branch, Action::ChooseMode { mode: 0 });
    act(
        &mut copy_branch,
        Action::ChooseTarget {
            target: Target::Spell(skydiver),
        },
    );
    pay(&mut copy_branch);
    resolve_top(&mut copy_branch);
    let copy = copy_branch.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let token = copy.source().unwrap().id;
    assert_eq!(copy.x, Some(2));
    resolve_top(&mut copy_branch);
    reject(
        &mut copy_branch,
        Action::ChooseTarget {
            target: Target::Card(deck),
        },
    );
    act(
        &mut copy_branch,
        Action::ChooseTarget {
            target: Target::Card(bow),
        },
    );
    resolve_top(&mut copy_branch);
    assert_eq!(copy_branch.object_view(bow).controller, p);
    assert_eq!(
        copy_branch.state.objects[bow as usize].attached_to,
        Some(copy_branch.object_ref(token))
    );
    assert_eq!(
        copy_branch.state.players[p.index()].turn_facts.kicked_casts,
        1
    );

    resolve_top(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(deck),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(dagger),
        },
    );
    let mut departed = game.clone();
    departed.state.players[p.index()].mana = BLUE;
    let bounce = put(&mut departed, p, "Unsummon", Zone::Hand);
    cast(&mut departed, bounce, Some(Target::Card(skydiver)));
    settle(&mut departed);
    assert_eq!(departed.object_view(skydiver).zone, Zone::Hand);
    assert_eq!(departed.object_view(dagger).controller, p);
    assert!(
        departed.state.objects[dagger as usize]
            .attached_to
            .is_none()
    );
    settle(&mut game);
    assert_eq!(
        game.state.objects[dagger as usize].attached_to,
        Some(game.object_ref(skydiver))
    );
    assert_eq!(game.object_view(dagger).controller, p);
}

#[test]
fn free_casts_waive_only_the_base_and_a_first_kick_discount_can_pay_the_positive_declaration() {
    let p = Player::P0;
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &VARIABLE),
        (Card::Divination, &FREE),
        (provider, &GECKO),
    ]);
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let offer = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, offer, None);
    game.state.players[p.index()].mana = [0; 6];
    resolve_top(&mut game);
    let object = game.object_ref(spell);
    let cast_free = Action::CastFreeDuringResolution {
        object,
        face: CastFace::Normal,
    };
    let mut unfunded = game.clone();
    act(&mut unfunded, cast_free.clone());
    reject(&mut unfunded, Action::ChooseKicker { pay: true });
    act(&mut unfunded, Action::ChooseKicker { pay: false });
    pay(&mut unfunded);
    let receipt = unfunded.state.stack.last().unwrap();
    assert_eq!(receipt.x, None);
    assert_eq!(receipt.cast.unwrap().payment, [0; 6]);
    spawn(&mut game, p, provider, Zone::Battlefield);
    act(&mut game, cast_free);
    act(&mut game, Action::ChooseKicker { pay: true });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 1,
            maximum: 1
        }]
    );
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap();
    assert_eq!(receipt.x, Some(1));
    assert_eq!(receipt.mana_value(), 2);
    assert_eq!(receipt.cast.unwrap().payment, [0; 6]);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
}

#[test]
fn kicked_entry_samples_current_opposing_nonbasic_lands_for_original_and_copy() {
    const SCALED_ENTRY: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        extras: &CardExtras {
            kicker_cost: Some(ManaCost {
                colored: BLUE,
                generic: 0,
            }),
            entry_counter_rules: &[EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::StatIfKicked(StatValue::NonbasicLands(
                    CastRelation::Opponent,
                )),
            }],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SCALED_ENTRY)]);
    let p = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
        put(&mut game, p, "Evolving Wilds", Zone::Battlefield);
        put(&mut game, p.other(), "Forest", Zone::Battlefield);
        put(&mut game, p.other(), "Evolving Wilds", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        put(&mut game, p.other(), "Evolving Wilds", Zone::Battlefield);
        if kicked {
            let copier = put(&mut game, p, "See Double", Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: copier });
            act(&mut game, Action::ChooseMode { mode: 0 });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Spell(spell),
                },
            );
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(
            game.counter_count(spell, CounterKind::PlusOne),
            if kicked { 2 } else { 0 }
        );
        if kicked {
            let copies: Vec<_> = game
                .observe(p)
                .objects
                .into_iter()
                .filter(|view| {
                    view.is_token()
                        && view.card == Card::HillGiant
                        && view.zone == Zone::Battlefield
                })
                .collect();
            assert_eq!(copies.len(), 1);
            assert_eq!(game.counter_count(copies[0].id, CounterKind::PlusOne), 2);
        }
    }
}
