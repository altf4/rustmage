//! Owned one-use graveyard permissions and spell-to-permanent type effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

const GRANTOR: CardRules = CardRules {
    effect: Effect::Permanent,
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
        program: &[Instruction::GrantCreatureGraveyardCastThisTurn {
            entry_counter: Some(CounterKind::Finality),
            additional_types: &["Vampire"],
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn grant(g: &mut Game, source: CardId) {
    if let Some(action) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { card, ability: 0, .. } if *card == source))
    {
        act(g, action);
    } else {
        act(
            g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if g.state.announcing.is_some() {
            pay(g);
        }
    }
    settle(g);
}

fn route(g: &Game, spell: CardId, permission: u64) -> Action {
    Action::AnnounceGraveyardPaid {
        object: g.object_ref(spell),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn ready(g: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::PayCosts { .. }
                    | Action::FinishTargets
                    | Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
            )
        });
    }
    panic!("paid graveyard scenario did not reach its next decision");
}

fn quiet(g: &mut Game) {
    ready(g, |g| {
        g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
    });
}

const JUMP_START: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantGraveyardJumpStartForColorCount(
            2,
        )],
    }],
    ..CardRules::EMPTY
};

const BOUNCE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::ReturnSpellToHand],
    ),
    ..CardRules::EMPTY
};

fn jump(g: &Game, card: CardId, face: CastFace) -> Action {
    Action::AnnounceJumpStart {
        object: g.object_ref(card),
        face,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn reach_discard(g: &mut Game) {
    ready(g, |g| {
        g.state.announcing.as_ref().is_some_and(|a| {
            matches!(g.state.pending, Pending::AdditionalCost { .. })
                && matches!(
                    a.cast_costs
                        .as_ref()
                        .and_then(|costs| costs.active_clause()),
                    Some(CastCostClause::OriginDiscard(_))
                )
        })
    });
}

#[test]
fn jump_start_discards_privately_and_exiles_on_every_stack_exit() {
    let grantor = Card::GrizzlyBears;
    let _fixture = fixture_rules::activate(&[(grantor, &JUMP_START), (card("Opt"), &BOUNCE_SPELL)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut g = scenario(player);
    let source = spawn(&mut g, player, grantor, Zone::Battlefield);
    let helix = put(&mut g, player, "Lightning Helix", Zone::Graveyard);
    let foreign = put(&mut g, opponent, "Lightning Helix", Zone::Graveyard);
    let mono = put(&mut g, player, "Shock", Zone::Graveyard);
    let three = put(&mut g, player, "Rakshasa's Bargain", Zone::Graveyard);
    let cancel = put(&mut g, opponent, "Cancel", Zone::Hand);
    let bounce = put(&mut g, opponent, "Opt", Zone::Hand);
    let action = jump(&g, helix, CastFace::Normal);
    reject(&mut g, action.clone());

    let discard = put(&mut g, player, "Forest", Zone::Hand);
    for ineligible in [foreign, mono, three] {
        let action = jump(&g, ineligible, CastFace::Normal);
        reject(&mut g, action);
    }
    let mut absent = g.clone();
    absent.move_object(source, Zone::Exile);
    reject(&mut absent, action.clone());
    g.state.active = opponent;
    g.state.priority = player;
    act(&mut g, action);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    reach_discard(&mut g);
    let hidden = g.observe(opponent);
    assert!(hidden.objects.iter().all(|object| object.id != discard));
    let pay_discard = Action::ChooseAdditionalCost {
        object: g.object_ref(discard),
    };
    let foreign_payment = Action::ChooseAdditionalCost {
        object: g.object_ref(cancel),
    };
    reject(&mut g, foreign_payment);
    let mut stale = g.clone();
    stale.move_object(discard, Zone::Library);
    stale.move_object(discard, Zone::Hand);
    reject(&mut stale, pay_discard.clone());

    let snapshot = g.snapshot();
    let revision = g.revision();
    let index = g
        .legal_actions()
        .iter()
        .position(|a| *a == pay_discard)
        .unwrap();
    let mut indexed = g.clone();
    act(&mut g, pay_discard.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(g.snapshot(), indexed.snapshot());
    ready(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);

    for response in [cancel, bounce] {
        let mut stopped = g.clone();
        if stopped.actor() == Some(player) {
            act(&mut stopped, Action::Pass);
        }
        cast(&mut stopped, response, Some(Target::Spell(helix)));
        quiet(&mut stopped);
        assert_eq!(stopped.object_view(helix).zone, Zone::Exile);
        assert_eq!(stopped.state.players[opponent.index()].life, 20);
    }
    g.move_object(source, Zone::Graveyard);
    quiet(&mut g);
    assert_eq!(g.object_view(helix).zone, Zone::Exile);
    assert_eq!(g.state.players[opponent.index()].life, 17);
    assert_eq!(g.state.players[player.index()].life, 23);

    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, pay_discard);
    quiet(&mut indexed);
    assert_eq!(indexed.object_view(helix).zone, Zone::Exile);
}

#[test]
fn jump_start_uses_the_proposed_adventure_face_and_keeps_the_alternative_cost() {
    let grantor = Card::GrizzlyBears;
    let _fixture = fixture_rules::activate(&[(grantor, &JUMP_START)]);
    let player = Player::P0;
    let mut g = scenario(player);
    spawn(&mut g, player, grantor, Zone::Battlefield);
    let leyline = put(&mut g, player, "Leyline of Mutation", Zone::Battlefield);
    let adventure = put(
        &mut g,
        player,
        "Kellan, Inquisitive Prodigy",
        Zone::Graveyard,
    );
    let discard = put(&mut g, player, "Island", Zone::Hand);
    let wrong_face = jump(&g, adventure, CastFace::Normal);
    reject(&mut g, wrong_face);
    let mut off_turn = g.clone();
    off_turn.state.active = player.other();
    let sorcery = jump(&off_turn, adventure, CastFace::Adventure);
    reject(&mut off_turn, sorcery);

    let cost = ManaCost {
        colored: [1, 1, 1, 1, 1, 0],
        generic: 0,
    };
    let alternate = Action::AnnounceCastWithManaAlternative {
        object: g.object_ref(adventure),
        provider: g.object_ref(leyline),
        face: CastFace::Adventure,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::JumpStart,
    };
    act(&mut g, alternate);
    reach_discard(&mut g);
    let payment = Action::ChooseAdditionalCost {
        object: g.object_ref(discard),
    };
    act(&mut g, payment);
    ready(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        cost.colored
    );
    ready(&mut g, |g| {
        matches!(g.state.pending, Pending::ZoneReplacement { .. })
    });

    for (effect, permission) in [
        (ZoneReplacementKind::Exile, false),
        (ZoneReplacementKind::AdventureExile, true),
    ] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        quiet(&mut branch);
        assert_eq!(branch.object_view(adventure).zone, Zone::Exile);
        assert_eq!(branch.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(branch.can_play_adventure(player, adventure), permission);
    }
}

#[test]
fn each_resolution_grants_one_cast_and_an_independent_permission_does_not_spend_it() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &GRANTOR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let first = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let second = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let separate = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Healer's Hawk", Zone::Graveyard);
    let noncreature = put(&mut g, p, "Disenchant", Zone::Graveyard);
    grant(&mut g, source);
    g.untap_objects(&[source], untap_rules::UntapCause::Effect);
    grant(&mut g, source);
    g.move_object(source, Zone::Graveyard);
    let permissions = g.observe(p).paid_graveyard_cast_permissions;
    assert_eq!(permissions.len(), 2);
    assert_ne!(permissions[0].id, permissions[1].id);
    let first_id = permissions[0].id;
    for id in [foreign, noncreature] {
        let action = route(&g, id, first_id);
        reject(&mut g, action);
    }
    g.grant_graveyard_permission(p, g.object_ref(separate), GraveyardCastKind::Cast);
    act(&mut g, Action::AnnounceCast { card: separate });
    pay(&mut g);
    quiet(&mut g);
    assert!(!g.has_subtype(separate, "Vampire"));
    assert_eq!(g.counter_count(separate, CounterKind::Finality), 0);
    assert_eq!(g.observe(p).paid_graveyard_cast_permissions, permissions);

    let action = route(&g, first, first_id);
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let revision = g.revision();
    let mut indexed = g.clone();
    act(&mut g, action.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.observe(p).paid_graveyard_cast_permissions.len(), 2);
    for branch in [&mut g, &mut indexed] {
        pay(branch);
        quiet(branch);
    }
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(
        g.observe(p).paid_graveyard_cast_permissions,
        permissions[1..]
    );
    let stale = route(&g, second, first_id);
    reject(&mut g, stale);
    let second_cast = route(&g, second, permissions[1].id);
    act(&mut g, second_cast);
    pay(&mut g);
    quiet(&mut g);
    assert!(g.observe(p).paid_graveyard_cast_permissions.is_empty());
    for id in [first, second] {
        assert!(g.has_subtype(id, "Vampire"));
        assert!(g.has_subtype(id, "Bird"));
        assert_eq!(g.counter_count(id, CounterKind::Finality), 1);
    }
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    pay(&mut indexed);
    quiet(&mut indexed);
    assert_eq!(
        indexed.observe(p).paid_graveyard_cast_permissions,
        permissions[1..]
    );
}

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSubtypeEntryCounters {
            subtype: "Vampire",
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::CreatureSubtype("Vampire"),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SubtypeEntersYou("Vampire"),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn added_spell_subtype_guides_cavern_mana_and_projects_into_entry_replacements() {
    let _rules =
        fixture_rules::activate(&[(card("Short Bow"), &GRANTOR), (card("Bear Cub"), &WATCHER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let cavern = put(&mut g, p, "Cavern of Souls", Zone::Battlefield);
    g.set_entry_value(
        g.object_ref(cavern),
        EntryChoiceValue::CreatureType(CreatureType::from_name("Vampire").unwrap()),
    );
    let spell = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    grant(&mut g, source);
    let permission = g.observe(p).paid_graveyard_cast_permissions[0].id;
    let action = route(&g, spell, permission);
    act(&mut g, action);
    assert!(g.has_subtype(spell, "Vampire"));
    assert_eq!(
        g.observe(p.other()).spell_characteristics[0].additional_creature_types,
        Some(&["Vampire"][..])
    );
    choose(&mut g, |a| {
        matches!(a, Action::ActivateMana { card, ability: 1, production, .. }
        if *card == cavern && *production == [1, 0, 0, 0, 0, 0])
    });
    pay(&mut g);
    let stack = g
        .state
        .stack
        .iter()
        .find(|item| item.kind == StackKind::Spell)
        .unwrap();
    assert!(g.observe(p).uncounterable_spell_ids.contains(&stack.id));
    quiet(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.counter_count(spell, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(spell, CounterKind::Finality), 1);
    g.move_object(spell, Zone::Hand);
    g.move_object(spell, Zone::Battlefield);
    assert!(!g.has_subtype(spell, "Vampire"));
    assert_eq!(g.counter_count(spell, CounterKind::Finality), 0);
}

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn copies_omit_the_cast_modifier_and_a_countered_spell_still_consumes_permission() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &GRANTOR), (card("Opt"), &COPY)]);
    let p = Player::P0;
    for counter in [false, true] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let spell = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
        let response = put(
            &mut g,
            p.other(),
            if counter { "Essence Scatter" } else { "Opt" },
            Zone::Hand,
        );
        grant(&mut g, source);
        let permission = g.observe(p).paid_graveyard_cast_permissions[0].id;
        let action = route(&g, spell, permission);
        act(&mut g, action);
        pay(&mut g);
        assert!(g.observe(p).paid_graveyard_cast_permissions.is_empty());
        act(&mut g, Action::Pass);
        cast(&mut g, response, Some(Target::Spell(spell)));
        if counter {
            quiet(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
            assert!(!g.has_subtype(spell, "Vampire"));
            assert!(g.observe(p).cast_entry_counters.is_empty());
            let consumed = route(&g, spell, permission);
            reject(&mut g, consumed);
        } else {
            ready(&mut g, |g| {
                g.state
                    .stack
                    .iter()
                    .any(|item| item.kind == StackKind::Spell && item.is_copy)
            });
            let copy = g
                .state
                .stack
                .iter()
                .find(|item| item.kind == StackKind::Spell && item.is_copy)
                .unwrap()
                .source
                .unwrap();
            assert!(!copy.facts.has_subtype("Vampire"));
            assert!(!g.has_subtype(copy.id, "Vampire"));
            quiet(&mut g);
            assert_eq!(g.object_view(copy.id).zone, Zone::Battlefield);
            assert!(!g.has_subtype(copy.id, "Vampire"));
            assert_eq!(g.counter_count(copy.id, CounterKind::Finality), 0);
            assert!(g.has_subtype(spell, "Vampire"));
        }
    }
}

#[test]
fn normal_timing_and_cleanup_apply_to_an_unspent_graveyard_permission() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &GRANTOR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let flash = put(&mut g, p, "Flock Impostor", Zone::Graveyard);
    let sorcery = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    grant(&mut g, source);
    let permission = g.observe(p).paid_graveyard_cast_permissions[0].id;
    g.state.step = Step::End;
    assert!(g.legal_actions().contains(&route(&g, flash, permission)));
    let wrong_timing = route(&g, sorcery, permission);
    reject(&mut g, wrong_timing);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.observe(p).paid_graveyard_cast_permissions.is_empty());
}

#[test]
fn disguise_from_graveyard_uses_the_paid_permission_and_its_public_creature_types() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &GRANTOR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let cavern = put(&mut g, p, "Cavern of Souls", Zone::Battlefield);
    g.set_entry_value(
        g.object_ref(cavern),
        EntryChoiceValue::CreatureType(CreatureType::from_name("Vampire").unwrap()),
    );
    let weapon = card("Concealed Weapon");
    let spell = spawn(&mut g, p, weapon, Zone::Graveyard);
    let foreign = spawn(&mut g, p.other(), weapon, Zone::Graveyard);
    grant(&mut g, source);
    g.move_object(source, Zone::Graveyard);
    let row = g.observe(p).paid_graveyard_cast_permissions[0];
    let disguise = |g: &Game, spell| Action::AnnounceGraveyardPaid {
        object: g.object_ref(spell),
        permission: row.id,
        face: CastFace::Normal,
        method: CastMethod::Disguise,
        flash_surcharge: false,
    };
    let normal = route(&g, spell, row.id);
    reject(&mut g, normal);
    let foreign = disguise(&g, foreign);
    reject(&mut g, foreign);
    let action = disguise(&g, spell);
    let mut out_of_time = g.clone();
    out_of_time.state.step = Step::End;
    reject(&mut out_of_time, action.clone());
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Graveyard);
    reject(&mut stale, action.clone());

    // An already tapped Cavern leaves only the two ordinary mana and the one
    // restricted to a Vampire creature spell. Legality must see the added type.
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    choose(&mut g, |a| {
        matches!(a, Action::ActivateMana {card, ability: 1, production, ..}
            if *card == cavern && *production == [0,1,0,0,0,0])
    });
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let revision = g.revision();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    act(&mut g, action.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(g.snapshot(), indexed.snapshot());
    let opponent = g.observe(p.other());
    let stack_view = &opponent.spell_characteristics[0];
    assert_eq!(stack_view.physical_card, card("@face-down/disguise"));
    assert_eq!(stack_view.colors, 0);
    assert_eq!(stack_view.mana_value, 0);
    assert_eq!(stack_view.additional_creature_types, Some(&["Vampire"][..]));
    assert_eq!(opponent.face_down_spells[0].underlying, Some(weapon));
    assert_eq!(g.observe(p).paid_graveyard_cast_permissions, [row]);
    for branch in [&mut g, &mut indexed] {
        pay(branch);
        assert!(branch.observe(p).paid_graveyard_cast_permissions.is_empty());
        let spell_id = branch
            .state
            .stack
            .iter()
            .find(|packet| packet.kind == StackKind::Spell)
            .unwrap()
            .id;
        assert!(
            branch
                .observe(p)
                .uncounterable_spell_ids
                .contains(&spell_id)
        );
        quiet(branch);
        let object = branch.object_ref(spell);
        assert!(branch.is_face_down(object));
        assert!(branch.has_subtype(spell, "Vampire"));
        assert_eq!(branch.counter_count(spell, CounterKind::Finality), 1);
        branch.state.players[p.index()].mana = [0, 0, 0, 3, 0, 0];
        choose(
            branch,
            |a| matches!(a, Action::BeginFaceUp {object: chosen, ..} if *chosen == object),
        );
        choose(branch, |a| matches!(a, Action::PayFaceUp { .. }));
        assert_eq!(branch.object_ref(spell), object);
        assert!(!branch.has_subtype(spell, "Vampire"));
        assert_eq!(branch.counter_count(spell, CounterKind::Finality), 1);
    }
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.observe(p).paid_graveyard_cast_permissions, [row]);
}

#[test]
fn a_printed_graveyard_warp_keeps_its_separate_permission_and_payment() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &GRANTOR)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let spell = put(&mut g, p, "Timeline Culler", Zone::Graveyard);
    grant(&mut g, source);
    let permissions = g.observe(p).paid_graveyard_cast_permissions;
    assert!(
        g.legal_actions()
            .contains(&route(&g, spell, permissions[0].id))
    );
    act(&mut g, Action::AnnounceWarp { card: spell });
    quiet(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(spell, CounterKind::Finality), 0);
    assert!(!g.has_subtype(spell, "Vampire"));
    assert_eq!(g.observe(p).paid_graveyard_cast_permissions, permissions);
}

const LEGENDARY_GRAVEYARD_PLAY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::ExileGraveyardCards(2),
                    any: &[CostMatch::Legendary],
                },
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantLegendaryGraveyardPlayThisTurn],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn select_payment(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn play_legend_from_graveyard(game: &Game, card: CardId) -> Option<Action> {
    let exact = game.object_ref(card);
    game.legal_actions().into_iter().find(|action| {
        matches!(
            *action,
            Action::AnnounceGraveyardPaid {
                object,
                face: CastFace::Normal,
                method: CastMethod::Normal,
                flash_surcharge: false,
                ..
            } | Action::PlayGrantedGraveyardLand { object, face: CastFace::Normal, .. }
                if object == exact
        )
    })
}

#[test]
fn legendary_graveyard_play_snapshots_at_resolution_and_respects_incarnation() {
    let grantor = card("Nutrient Block");
    let _rules = fixture_rules::activate(&[(grantor, &LEGENDARY_GRAVEYARD_PLAY)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, grantor, Zone::Battlefield);
        let first_cost = put(&mut game, player, "Skrelv, Defector Mite", Zone::Graveyard);
        let second_cost = put(
            &mut game,
            player,
            "Thalia, Guardian of Thraben",
            Zone::Graveyard,
        );
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let foreign = put(&mut game, opponent, "The Irencrag", Zone::Graveyard);
        let spell = put(&mut game, player, "The Irencrag", Zone::Graveyard);
        let land = put(&mut game, player, "Boseiju, Who Endures", Zone::Hand);
        let later = put(&mut game, player, "Eiganjo, Seat of the Empire", Zone::Hand);
        let alternative = put(
            &mut game,
            player,
            "Spider-Man, Web-Slinger",
            Zone::Graveyard,
        );
        let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
        let to_return = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[to_return as usize].tapped = true;

        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let mut short = game.clone();
        for unavailable in [second_cost, spell, alternative] {
            short.move_object(unavailable, Zone::Hand);
        }
        reject(&mut short, activate.clone());
        act(&mut game, activate);
        for unacceptable in [ordinary, foreign, land] {
            let choice = select_payment(&game, unacceptable);
            reject(&mut game, choice);
        }
        let first = select_payment(&game, first_cost);
        act(&mut game, first.clone());
        reject(&mut game, first);
        let second = select_payment(&game, second_cost);
        act(&mut game, second);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(first_cost).zone, Zone::Exile);
        assert_eq!(game.object_view(second_cost).zone, Zone::Exile);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(game.state.stack.len(), 1);

        game.move_object(source, Zone::Graveyard);
        game.move_object(land, Zone::Graveyard);
        settle(&mut game);
        game.move_object(later, Zone::Graveyard);
        for excluded in [ordinary, foreign, first_cost, second_cost, later] {
            assert!(play_legend_from_graveyard(&game, excluded).is_none());
        }
        let play_land = play_legend_from_graveyard(&game, land).unwrap();
        let cast_spell = play_legend_from_graveyard(&game, spell).unwrap();
        let after_grant = game.snapshot();
        let mut outside_main = game.clone();
        outside_main.state.step = Step::Upkeep;
        reject(&mut outside_main, play_land.clone());
        reject(&mut outside_main, cast_spell.clone());

        let mut spent_land_play = game.clone();
        let landscape = put(&mut spent_land_play, player, "Forest", Zone::Hand);
        act(&mut spent_land_play, Action::PlayLand { card: landscape });
        reject(&mut spent_land_play, play_land.clone());
        let mut replay = game.clone();
        let index = replay
            .legal_actions()
            .iter()
            .position(|a| *a == play_land)
            .unwrap();
        replay
            .apply_index(player, replay.revision(), index)
            .unwrap();
        act(&mut game, play_land.clone());
        assert_eq!(game.snapshot(), replay.snapshot());
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert!(!game.object_view(land).tapped);
        replay.restore(&after_grant).unwrap();
        act(&mut replay, play_land);
        assert_eq!(game.snapshot(), replay.snapshot());

        let mut stale = game.clone();
        stale.move_object(spell, Zone::Exile);
        stale.move_object(spell, Zone::Graveyard);
        reject(&mut stale, cast_spell.clone());
        assert!(play_legend_from_graveyard(&stale, spell).is_none());
        let mut countered = game.clone();
        act(&mut countered, cast_spell);
        pay(&mut countered);
        let cast_info = countered.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast_info.origin, Zone::Graveyard);
        assert!(!cast_info.permission_enters_tapped);
        assert!(!cast_info.exile_on_graveyard);
        act(&mut countered, Action::Pass);
        cast(&mut countered, counter, Some(Target::Spell(spell)));
        settle(&mut countered);
        assert_eq!(countered.object_view(spell).zone, Zone::Graveyard);
        assert!(play_legend_from_graveyard(&countered, spell).is_none());

        let mut discounted = game.clone();
        discounted.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
        choose(&mut discounted, |action| {
            matches!(
                action,
                Action::AnnounceWebSlinging {
                    card,
                    origin: PaidCastOrigin::GraveyardPaid { .. },
                    ..
                } if *card == alternative
            )
        });
        let return_creature = Action::PayWebSlingingReturn {
            object: discounted.object_ref(to_return),
        };
        ready(&mut discounted, |g| {
            g.legal_actions().contains(&return_creature)
        });
        act(&mut discounted, return_creature);
        ready(&mut discounted, |g| g.state.announcing.is_none());
        let cast_info = discounted.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast_info.method, CastMethod::WebSlinging);
        assert_eq!(cast_info.payment, [1, 0, 0, 0, 0, 0]);
        settle(&mut discounted);
        assert_eq!(discounted.object_view(to_return).zone, Zone::Hand);
        assert_eq!(discounted.object_view(alternative).zone, Zone::Battlefield);
        assert!(!discounted.object_view(alternative).tapped);

        game.begin_step(Step::End);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, opponent);
        assert!(
            game.observe(player)
                .paid_graveyard_cast_permissions
                .is_empty()
        );
    }
}

const FREE_COHORT_GRANT: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        ..LEGENDARY_GRAVEYARD_PLAY.activated[0]
    }],
    ..LEGENDARY_GRAVEYARD_PLAY
};

#[test]
fn large_exact_graveyard_grants_share_one_metered_index_per_visit() {
    let grantor = card("Nutrient Block");
    let _rules = fixture_rules::activate(&[(grantor, &FREE_COHORT_GRANT)]);
    let player = Player::P0;
    for (board, graveyard, spacing) in [(320, 48, 8), (48, 192, 2)] {
        let mut game = scenario(player);
        // Exercise the index without funding every sorcery-speed spell in the menu.
        game.state.step = Step::Upkeep;
        let source = spawn(&mut game, player, grantor, Zone::Battlefield);
        for _ in 0..board {
            put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        }
        let earlier = put(&mut game, player, "The Irencrag", Zone::Hand);
        let candidates: Vec<_> = (0..graveyard)
            .map(|index| {
                let name = if index % spacing == 0 {
                    "The Irencrag"
                } else {
                    "Bear Cub"
                };
                put(&mut game, player, name, Zone::Graveyard)
            })
            .collect();
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        act(&mut game, activate.clone());
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        settle(&mut game);

        let initial = game.observe(player).paid_graveyard_cast_permissions;
        let expected: Vec<_> = candidates
            .iter()
            .step_by(spacing)
            .map(|&id| game.object_ref(id))
            .collect();
        assert_eq!(
            initial
                .iter()
                .filter_map(|row| row.exact_card)
                .collect::<Vec<_>>(),
            expected
        );
        let saved = game.snapshot();
        let mut branch = game.clone();
        branch.move_object(earlier, Zone::Graveyard);
        act(&mut branch, activate);
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        settle(&mut branch);
        let permissions = branch.observe(player).paid_graveyard_cast_permissions;
        assert_eq!(permissions[0].exact_card, Some(branch.object_ref(earlier)));
        assert_eq!(permissions[1..], initial);
        assert_eq!(game.snapshot(), saved);

        let next_id = permissions[0].id;
        let mut expected_permissions = initial.iter();
        Game::limit_next_legality_check(12 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for (index, &id) in candidates.iter().enumerate() {
                    let expected =
                        (index % spacing == 0).then(|| *expected_permissions.next().unwrap());
                    let found = game.paid_graveyard_permission(
                        player,
                        game.object_ref(id),
                        CastFace::Normal,
                        CastMethod::Normal,
                        expected.map_or(next_id, |row| row.id),
                    );
                    assert_eq!(found, expected);
                }
            })
        })
        .expect("repeated graveyard permission checks share a single object index");
    }
}
