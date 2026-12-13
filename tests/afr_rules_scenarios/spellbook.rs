//! Target movement, linked cards and casting prices follow the resolving source incarnation.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*, rng::Rng};

const ONE: ManaCost = ManaCost {
    generic: 1,
    ..ManaCost::ZERO
};
const GRAVE_SPELL: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 12,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const BOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        sorcery: true,
        once_per_turn: false,
        targets: TargetPlan::Single(TargetSpec::one(GRAVE_SPELL)),
        program: &[
            Instruction::ExileTargetForLinkedCopy,
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast { alternative: None },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::CopyRememberedCardMayCast {
                alternative: Some(ONE),
            },
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::CopyLinkedExileCardsCastFree,
        ],
    }],
    ..CardRules::EMPTY
};
fn book_action(g: &Game, source: CardId, target: CardId) -> Option<Action> {
    g.legal_actions().into_iter().find(|a|matches!(a,Action::Activate{card,ability:0,target:Some(Target::Card(id)),..} if *card==source && *id==target))
}
fn activate(g: &mut Game, source: CardId, target: CardId) {
    if let Some(direct) = book_action(g, source, target) {
        act(g, direct);
    } else {
        act(
            g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(g, Action::FinishTargets);
        }
        if g.state.announcing.is_some() {
            pay(g);
        }
    }
}
fn resolve(g: &mut Game, seed: u64) {
    g.state.rng = Rng(seed);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn copies(g: &Game) -> Vec<ObjectRef> {
    g.state
        .resolution_free_casts
        .as_ref()
        .unwrap()
        .remaining
        .clone()
}
fn cast_copy(copy: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object: copy,
        face: CastFace::Normal,
    }
}

#[test]
fn die_controls_the_exact_copy_price_and_ordinary_targeting_and_x_costs_still_apply() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::Plains, Zone::Battlefield);
    let original = put(&mut root, p.other(), "Exsanguinate", Zone::Graveyard);
    let bystander = put(&mut root, p, "Exsanguinate", Zone::Graveyard);
    let mut off = root.clone();
    off.state.step = Step::Upkeep;
    assert!(book_action(&off, source, original).is_none());
    reject(
        &mut off,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    activate(&mut root, source, original);
    let save = root.snapshot();
    let mut normal = root.clone();
    let mut flat = root.clone();
    drop(root);
    resolve(&mut normal, 20); // natural 5
    resolve(&mut flat, 26); // natural 15
    assert_eq!(normal.object_view(original).zone, Zone::Exile);
    assert_eq!(flat.object_view(bystander).zone, Zone::Graveyard);
    let copy = copies(&normal)[0];
    assert_ne!(copy.card, original);
    assert_eq!(normal.object_view(copy.card).owner, p);
    let not_copy = cast_copy(normal.object_ref(original));
    reject(&mut normal, not_copy);
    let action = cast_copy(copy);
    let start = normal.snapshot();
    let mut indexed = normal.clone();
    let index = normal
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut normal, action.clone());
    assert_eq!(normal.snapshot(), indexed.snapshot());
    act(&mut normal, Action::ChooseX { value: 3 });
    pay(&mut normal);
    let packet = normal.state.stack.last().unwrap();
    assert_eq!(packet.cast.unwrap().method, CastMethod::Normal);
    assert_eq!(packet.cast.unwrap().payment.iter().sum::<u32>(), 5);
    indexed.restore(&start).unwrap();
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(indexed.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(indexed.object_view(original).zone, Zone::Exile);

    let mid = cast_copy(copies(&flat)[0]);
    let mut broke = flat.clone();
    broke.state.players[p.index()].mana = [0; 6];
    reject(&mut broke, mid.clone());
    flat.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut flat, mid);
    reject(&mut flat, Action::ChooseX { value: 1 });
    pay(&mut flat);
    let packet = flat.state.stack.last().unwrap();
    assert_eq!(packet.x, Some(0));
    assert_eq!(
        packet.cast.unwrap().method,
        CastMethod::ResolutionAlternative
    );
    assert_eq!(packet.cast.unwrap().payment, [0, 0, 0, 0, 0, 1]);
    act(&mut flat, Action::FinishResolutionCasts);
    settle(&mut flat);

    flat.restore(&save).unwrap();
    flat.move_object(original, Zone::Hand);
    flat.move_object(original, Zone::Graveyard);
    let rng = flat.state.rng;
    act(&mut flat, Action::Pass);
    act(&mut flat, Action::Pass);
    assert_eq!(flat.state.rng, rng);
    assert!(flat.state.resolution_free_casts.is_none());
}

#[test]
fn high_roll_copies_each_still_exiled_card_linked_to_the_old_source_and_allows_any_subset() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let book = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let other = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let a = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    let b = put(&mut g, p, "Exsanguinate", Zone::Graveyard);
    let c = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let separate = put(&mut g, p, "Negate", Zone::Graveyard);
    for (source, card) in [(book, a), (book, c), (other, separate)] {
        g.state.objects[source as usize].tapped = false;
        activate(&mut g, source, card);
        resolve(&mut g, 20);
        act(&mut g, Action::FinishResolutionCasts);
    }
    g.move_object(c, Zone::Graveyard);
    g.move_object(c, Zone::Exile);
    let old = g.object_ref(book);
    g.state.objects[book as usize].tapped = false;
    activate(&mut g, book, b);
    g.move_object(book, Zone::Hand);
    g.move_object(book, Zone::Battlefield);
    resolve(&mut g, 17); // natural 20
    let offers = copies(&g);
    assert_eq!(offers.len(), 2);
    let first = *offers
        .iter()
        .find(|o| g.object_view(o.card).card == Card::Divination)
        .unwrap();
    let second = *offers
        .iter()
        .find(|o| g.object_view(o.card).card == g.object_view(b).card)
        .unwrap();
    let checkpoint = g.snapshot();
    let mut reverse = g.clone();
    for (game, order) in [(&mut g, [first, second]), (&mut reverse, [second, first])] {
        game.state.players[p.index()].mana = [0; 6];
        for card in order {
            act(game, cast_copy(card));
            pay(game);
            assert_eq!(
                game.state.stack.last().unwrap().cast.unwrap().payment,
                [0; 6]
            );
        }
        act(game, Action::FinishResolutionCasts);
        settle(game);
    }
    g.restore(&checkpoint).unwrap();
    act(&mut g, cast_copy(second));
    pay(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    for id in [a, b, c, separate] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.object_view(first.card).zone, Zone::Outside);
    assert_ne!(g.object_ref(book), old);
    let fresh = put(&mut g, p, "Shock", Zone::Graveyard);
    activate(&mut g, book, fresh);
    resolve(&mut g, 17);
    assert_eq!(copies(&g).len(), 1);
}

#[test]
fn prevented_exile_can_copy_the_original_from_its_public_zone_but_adds_no_link() {
    let _rules = fixture_rules::activate(&[(Card::Plains, &BOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let book = spawn(&mut g, p, Card::Plains, Zone::Battlefield);
    let target = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    activate(&mut g, book, target);
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
        }
    }
    let _clear = Clear;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(Some(g.object_ref(target))));
    resolve(&mut g, 26);
    let copy = copies(&g)[0];
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    assert_eq!(g.object_view(copy.card).zone, Zone::Graveyard);
    assert!(g.legal_actions().contains(&cast_copy(copy)));
    assert!(
        g.linked_exile_for_origin(g.object_ref(book), None)
            .is_empty()
    );
}

const PERMANENT: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 16,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
pub(super) const POLYMORPH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(PERMANENT),
            TargetSpec::one(TargetRule::Grouped {
                base: &PERMANENT,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::CopyTargetGroupsForIncarnation {
            recipient: 0,
            blueprint: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn lasting_target_copy_snapshots_copiable_values_detaches_equipment_and_preserves_counters() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &POLYMORPH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = put(&mut g, p, "Basilisk Collar", Zone::Battlefield);
    let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blueprint = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let model = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let copied = put(&mut g, p, "Divination", Zone::Hand);
    // First make the blueprint a copy; this is the recipe the Equipment will acquire.
    announce(
        &mut g,
        copied,
        &[Target::Card(blueprint), Target::Card(model)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(blueprint).name, "Shivan Dragon");
    assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(bearer)));
    g.set_counters(equipment, Counters::of(CounterKind::PlusOne, 2));
    g.set_counters(blueprint, Counters::of(CounterKind::PlusOne, 3));
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(equipment),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(equipment),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(blueprint),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    let on_stack = g.snapshot();
    let mut stale = g.clone();
    stale.move_object(blueprint, Zone::Graveyard);
    stale.move_object(blueprint, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(equipment).name, "Basilisk Collar");
    assert_eq!(
        stale.state.objects[equipment as usize].attached_to,
        Some(stale.object_ref(bearer))
    );
    stale.restore(&on_stack).unwrap();
    stale.move_object(equipment, Zone::Hand);
    stale.move_object(equipment, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(equipment).name, "Basilisk Collar");

    settle(&mut g);
    assert_eq!(g.object_view(equipment).name, "Shivan Dragon");
    assert!(g.state.objects[equipment as usize].attached_to.is_none());
    assert_eq!(stats(&g, equipment), (7, 7));
    assert_eq!(stats(&g, blueprint), (8, 8));
    let object = g.object_ref(equipment);
    g.move_object(blueprint, Zone::Hand);
    g.finish_cleanup();
    g.finish_cleanup();
    assert_eq!(g.object_view(equipment).name, "Shivan Dragon");
    assert_eq!(g.object_ref(equipment), object);
    let check = g.snapshot();
    g.move_object(equipment, Zone::Hand);
    assert_eq!(g.object_view(equipment).name, "Basilisk Collar");
    g.restore(&check).unwrap();
    assert_eq!(g.object_view(equipment).name, "Shivan Dragon");
}

const TALISMAN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SourceDealtCombatDamage),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeAttachmentGrantor { skip_if_unpaid: 1 },
            Instruction::CreateCopyToken {
                subject: Subject::Source,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn a_polymorph_copy_can_keep_the_old_drake_and_choose_its_new_incarnation_as_another_target() {
    fn reach_copy_choice(game: &mut Game) {
        for _ in 0..16 {
            if game.observe(game.actor().unwrap()).retarget.is_some() {
                return;
            }
            choose(game, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
        panic!("Teach by Example never offered the copy's targets");
    }
    let p = Player::P1;
    let mut game = scenario(p);
    let drake = put(&mut game, p, "Stormchaser Drake", Zone::Battlefield);
    let giant = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let teacher = put(&mut game, p, "Teach by Example", Zone::Hand);
    let spell = put(&mut game, p, "True Polymorph", Zone::Hand);
    let blink = put(&mut game, p, "Scrollshift", Zone::Hand);
    let original = game.object_ref(drake);
    cast(&mut game, teacher, None);
    settle(&mut game);
    announce(
        &mut game,
        spell,
        &[Target::Card(drake), Target::Card(giant)],
    );
    while game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PutTrigger { .. }))
    {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let new_model = |id| Action::SetStackTarget {
        index: 1,
        target: Target::Card(id),
    };
    let mut still_here = game.clone();
    reach_copy_choice(&mut still_here);
    act(&mut still_here, new_model(drake));
    reject(&mut still_here, Action::FinishStackTargets);
    act(&mut still_here, new_model(bear));
    act(&mut still_here, Action::FinishStackTargets);
    // The Drake's trigger is above the copy that now makes the live recipient a Bear.
    pass_pair(&mut still_here);
    pass_pair(&mut still_here);
    assert_eq!(still_here.object_view(drake).name, "Grizzly Bears");
    settle(&mut still_here);
    assert_eq!(still_here.object_view(drake).name, "Hill Giant");

    cast(&mut game, blink, Some(Target::Card(drake)));
    reach_copy_choice(&mut game);
    let returned = game.object_ref(drake);
    assert_ne!(returned, original);
    let before = game.observe(p).retarget.unwrap();
    assert_eq!(before.original[0].object, Some(original));
    assert_eq!(before.original[1].object, Some(game.object_ref(giant)));
    act(&mut game, new_model(drake));
    let edited = game.observe(p).retarget.unwrap();
    assert_eq!(edited.item.targets[0], before.original[0]);
    assert_eq!(edited.item.targets[1].object, Some(returned));

    let saved = game.snapshot();
    let draws = game.observe(p).players[p.index()].cards_drawn_this_turn;
    let finish = Action::FinishStackTargets;
    let mut indexed = game.clone();
    let slot = game
        .legal_actions()
        .iter()
        .position(|a| a == &finish)
        .expect("the kept stale target and the returned permanent are distinct legal choices");
    act(&mut game, finish);
    indexed.restore(&saved).unwrap();
    indexed.apply_index(p, indexed.revision(), slot).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    let public = game.observe(p.other());
    let copy = public.stack.iter().find(|item| item.is_copy).unwrap();
    assert_eq!(copy.targets[0].object, Some(original));
    assert_eq!(copy.targets[1].object, Some(returned));
    assert_eq!(
        public.stack.last().unwrap().source().unwrap().object,
        returned
    );
    assert_eq!(
        public
            .stack
            .iter()
            .filter(|item| {
                item.source()
                    .is_some_and(|source| source.object == returned)
            })
            .count(),
        1
    );
    pass_pair(&mut game);
    assert_eq!(
        game.observe(p.other()).players[p.index()].cards_drawn_this_turn,
        draws + 1
    );
    settle(&mut game);
    let surviving = game.object_view(drake);
    assert_eq!(
        (surviving.reference, surviving.name),
        (returned, "Stormchaser Drake")
    );
    assert!(surviving.temporary_copy.is_none());
    assert_eq!(game.object_view(giant).name, "Hill Giant");
}

#[test]
fn combat_trigger_copies_the_bearers_last_copiable_values_only_after_its_controller_pays() {
    let equipment = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &TALISMAN)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let first = spawn(&mut root, p, equipment, Zone::Battlefield);
    let second = spawn(&mut root, p, equipment, Zone::Battlefield);
    let bearer = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    let another = spawn(&mut root, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let grantor = root.object_ref(first);
    let original = root.object_ref(bearer);
    assert!(root.attach_equipment(grantor, original));
    root.state.step = Step::Attackers;
    root.state.pending = Pending::Attackers;
    act(&mut root, Action::Attack { card: bearer });
    act(&mut root, Action::FinishAttackers);
    pass_pair(&mut root);
    act(&mut root, Action::FinishBlockers);
    pass_pair(&mut root);
    let packet = root.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, original);
    assert_eq!(packet.attachment_trigger.as_ref().unwrap().grantor, grantor);
    let before = root.snapshot();

    let mut stolen = root.clone();
    stolen.record_control(grantor, p.other(), None);
    pass_pair(&mut stolen);
    assert_eq!(stolen.state.pending, Pending::Priority);
    assert!(stolen.state.stack.is_empty());
    assert_eq!(stolen.object_view(first).zone, Zone::Battlefield);
    let mut blinked = root.clone();
    blinked.move_object(first, Zone::Hand);
    blinked.move_object(first, Zone::Battlefield);
    pass_pair(&mut blinked);
    assert!(blinked.state.stack.is_empty());
    assert_eq!(blinked.object_view(first).zone, Zone::Battlefield);
    assert!(!blinked.state.objects.iter().any(|o| o.is_token()));

    assert!(root.attach_equipment(grantor, root.object_ref(another)));
    root.apply_temporary_copy(
        original,
        CopyRecipe::new(Card::GoblinPiker),
        CopyDeadline::Permanent,
    );
    root.set_counters(bearer, Counters::of(CounterKind::PlusOne, 4));
    root.move_object(bearer, Zone::Graveyard);
    pass_pair(&mut root);
    let wrong = Action::Sacrifice {
        object: root.object_ref(second),
    };
    reject(&mut root, wrong);
    let action = Action::Sacrifice { object: grantor };
    let saved = root.snapshot();
    let i = root
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    drop(root);
    act(&mut raw, action);
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.object_view(first).zone, Zone::Graveyard);
    assert_eq!(raw.object_view(second).zone, Zone::Battlefield);
    let tokens: Vec<_> = raw
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_token() && o.zone == Zone::Battlefield)
        .collect();
    assert_eq!(tokens.len(), 1);
    let token = tokens[0].0 as CardId;
    assert_eq!(raw.object_view(token).card, Card::GoblinPiker);
    assert_eq!(stats(&raw, token), (2, 1));
    assert_eq!(raw.object_view(token).controller, p);
    raw.restore(&saved).unwrap();
    act(&mut raw, Action::DeclineEffectPayment);
    assert!(!raw.state.objects.iter().any(|o| o.is_token()));
    raw.restore(&before).unwrap();
    assert_eq!(raw.object_view(bearer).name, "Grizzly Bears");
}

const CAST_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::ColoredStat {
        color: ChoiceColor::Blue,
        value: StatValue::InstantSorcerySpellsCastThisTurn,
        factor: 1,
    },
};
const OWN_SPELLS: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 12,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVE_COST: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, CAST_DISCOUNT)],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::SelfGraveyardCastWithAdditionalCosts {
                life: 0,
                additional: AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(4),
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 12,
                        nonland: false,
                        other: true,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                },
            },
        ],
    },
];
const GRAVE_CASTER: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: GRAVE_COST,
    extras: &rustmage_core::cards::authored::CardExtras {
        cost_reductions: &[CAST_DISCOUNT],
        static_ability_groups: GRAVE_COST,
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: OWN_SPELLS,
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ExileTargetCopyCastPaid],
    }],
    ..CardRules::EMPTY
};
fn choose_cost(g: &mut Game, clause: CastCostClause) {
    let view = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let index = view
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause: index });
}

#[test]
fn own_actual_instants_reduce_blue_in_hand_or_graveyard_and_only_four_own_spell_cards_pay() {
    // The fixture identity costs 4UU. Its two blue symbols demonstrate saturation
    // without accidentally reducing the generic component.
    let identity = Card::from_name("Djinn of the Fountain").unwrap();
    let _rules = fixture_rules::activate(&[(identity, &GRAVE_CASTER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, identity, Zone::Graveyard);
    let other_card = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let fillers = [
        put(&mut g, p, "Negate", Zone::Graveyard),
        put(&mut g, p, "Divination", Zone::Graveyard),
    ];
    let first = put(&mut g, p, "Shock", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, first, Some(Target::Player(p.other())));
    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, enemy, Some(Target::Player(p)));
    settle(&mut g);
    let route = Action::AnnounceGraveyardAdditionalCosts { card: source };
    reject(&mut g, route.clone());
    let second = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, second, Some(Target::Player(p.other())));
    settle(&mut g);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, route.clone());
    g.state.players[p.index()].mana[5] = 4;
    let checkpoint = g.snapshot();
    let mut hand = g.clone();
    hand.move_object(source, Zone::Hand);
    cast(&mut hand, source, None);
    assert_eq!(
        hand.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 0, 0, 4]
    );
    for id in [fillers[0], fillers[1], first, second] {
        assert_eq!(hand.object_view(id).zone, Zone::Graveyard);
    }
    act(&mut g, route);
    act(&mut g, Action::BeginOrderedCosts);
    choose_cost(&mut g, CastCostClause::Additional);
    for id in [source, other_card, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let mut indexed = g.clone();
    for id in [fillers[0], fillers[1], first, second] {
        let action = Action::ChooseAdditionalCost {
            object: g.object_ref(id),
        };
        let i = g.legal_actions().iter().position(|a| a == &action).unwrap();
        act(&mut g, action);
        indexed.apply_index(p, indexed.revision(), i).unwrap();
        assert_eq!(g.snapshot(), indexed.snapshot());
    }
    choose_cost(&mut g, CastCostClause::Mana);
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Graveyard
    );
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Battlefield);
    assert!(g.state.players[p.index()].mana.iter().all(|&m| m == 0));
    for id in [fillers[0], fillers[1], first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn attack_offer_is_optional_and_only_an_exact_own_graveyard_spell_can_be_copied() {
    let identity = Card::from_name("Djinn of the Fountain").unwrap();
    let _rules = fixture_rules::activate(&[(identity, &GRAVE_CASTER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = spawn(&mut g, p, identity, Zone::Battlefield);
    let own = put(&mut g, p, "Divination", Zone::Graveyard);
    let opponent = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: bearer });
    act(&mut g, Action::FinishAttackers);
    for id in [wrong, opponent] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pass_pair(&mut none);
    assert_eq!(none.object_view(own).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    pass_pair(&mut g);
    let copy = copies(&g)[0];
    let mut accept = g.clone();
    act(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.object_view(own).zone, Zone::Exile);
    assert_eq!(g.object_view(copy.card).zone, Zone::Outside);
    act(&mut accept, cast_copy(copy));
    pay(&mut accept);
    assert_eq!(
        accept
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .payment
            .iter()
            .sum::<u32>(),
        3
    );
}

const LAUGHTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileUntilTotalManaValue {
            players: PlayerSet::Opponent,
            minimum: 20,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn exile_stops_at_the_first_actual_total_including_zero_values_and_publicly_exposing_only_the_prefix()
 {
    let _rules = fixture_rules::activate(&[(Card::Divination, &LAUGHTER)]);
    for (p, last) in [(Player::P0, "Exsanguinate"), (Player::P1, "Hill Giant")] {
        let mut g = scenario(p);
        let opponent = p.other();
        let own_before = g.state.players[p.index()].library.clone();
        let underneath = put(&mut g, opponent, "Grizzly Bears", Zone::Library);
        let threshold = put(&mut g, opponent, last, Zone::Library);
        let mut hits = vec![threshold];
        for name in [
            "Shivan Dragon",
            "Forest",
            "Shivan Dragon",
            "Shivan Dragon",
            "Forest",
        ] {
            hits.push(put(&mut g, opponent, name, Zone::Library));
        }
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        let saved = g.snapshot();
        let pass = g
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        let mut indexed = g.clone();
        let actor = g.actor().unwrap();
        indexed
            .apply_index(actor, indexed.revision(), pass)
            .unwrap();
        act(&mut g, Action::Pass);
        assert_eq!(g.snapshot(), indexed.snapshot());
        assert_eq!(g.top_library_card(opponent), Some(underneath));
        assert_eq!(g.state.players[p.index()].library, own_before);
        assert_eq!(
            g.object_mana_value(threshold),
            if last == "Exsanguinate" { 2 } else { 4 }
        );
        for viewer in [p, opponent] {
            let view = g.observe(viewer);
            for &id in &hits {
                assert!(
                    view.objects
                        .iter()
                        .any(|o| o.id == id && o.zone == Zone::Exile)
                );
            }
            assert!(!view.objects.iter().any(|o| o.id == underneath));
        }
        assert!(!g.state.players[opponent.index()].attempted_empty_draw);
        indexed.restore(&saved).unwrap();
        assert!(
            hits.iter()
                .all(|&id| indexed.object_view(id).zone == Zone::Library)
        );
    }
}
#[test]
fn short_library_and_prevented_or_redirected_exile_count_only_actual_exiles() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &LAUGHTER)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut root = scenario(p);
    let below = put(&mut root, opponent, "Forest", Zone::Library);
    let stuck = put(&mut root, opponent, "Shivan Dragon", Zone::Library);
    let first = put(&mut root, opponent, "Shivan Dragon", Zone::Library);
    let spell = spawn(&mut root, p, Card::Divination, Zone::Hand);
    cast(&mut root, spell, None);
    let mut short = root.clone();
    settle(&mut short);
    assert!(short.top_library_card(opponent).is_none());
    assert!(short.outcome().is_none());
    assert!(!short.state.players[opponent.index()].attempted_empty_draw);
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
            zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD.with(|cell| cell.set(None));
        }
    }
    let _clear = Clear;
    let mut stopped = root.clone();
    zone_replacements::TEST_PREVENT_ZONE_MOVE
        .with(|cell| cell.set(Some(stopped.object_ref(stuck))));
    settle(&mut stopped);
    assert_eq!(stopped.object_view(first).zone, Zone::Exile);
    assert_eq!(stopped.object_view(stuck).zone, Zone::Library);
    assert_eq!(stopped.object_view(below).zone, Zone::Library);
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|cell| cell.set(None));
    // With the redirected six-mana top card, only three subsequent six-mana
    // cards have reached exile: the two-mana card underneath is also required.
    let bottom = put(&mut root, opponent, "Grizzly Bears", Zone::Library);
    let fallback = put(&mut root, opponent, "Goblin Piker", Zone::Library);
    for _ in 0..3 {
        put(&mut root, opponent, "Shivan Dragon", Zone::Library);
    }
    let redirected = put(&mut root, opponent, "Shivan Dragon", Zone::Library);
    zone_replacements::TEST_REDIRECT_EXILE_TO_BATTLEFIELD
        .with(|cell| cell.set(Some(root.object_ref(redirected))));
    settle(&mut root);
    assert_eq!(root.object_view(redirected).zone, Zone::Battlefield);
    assert_eq!(root.object_view(fallback).zone, Zone::Exile);
    assert_eq!(root.top_library_card(opponent), Some(bottom));
}
