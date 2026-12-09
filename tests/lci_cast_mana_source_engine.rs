//! Mana source rules observe the committed payment, not a possible funding plan.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WHITE_TWO: Mana = [2, 0, 0, 0, 0, 0];

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

const fn producer(tap: bool, sacrifice: bool) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap,
            sacrifice,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed(WHITE_TWO))],
        sorcery: false,
        once_per_turn: false,
    }
}

const SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[producer(true, false)],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastUsingSourceMana(CastFilter::AnyOf(&[
            CastFilter::Artifact,
            CastFilter::Creature,
        ])),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::CastSpellManaValue,
        )],
    }],
    ..CardRules::EMPTY
};

const WHITE_THREE: Mana = [3, 0, 0, 0, 0, 0];
const WHITE_ONE: Mana = [1, 0, 0, 0, 0, 0];
const CREATURE_TAP: ManaProduction = ManaProduction::Tagged {
    production: &ManaProduction::any_color(1),
    quality: &ManaQuality {
        restriction: ManaRestriction::CreatureSpells,
        spell_bonus: ManaSpellBonus::None,
        retention: ManaRetention::Step,
    },
};
const CREATURE_RECEIPT: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::CreatureManaSpent {
        minimum: std::num::NonZeroU64::new(3).unwrap(),
        event: &TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
};
const RALLY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPermanentKeywords {
                kinds: 1,
                other: false,
                keywords: Keywords::VIGILANCE,
            },
            StaticAbilityFragment::ControlledPermanentTapMana {
                kinds: 1,
                production: CREATURE_TAP,
            },
        ],
    }],
    triggers: &[CREATURE_RECEIPT],
    ..CardRules::EMPTY
};
const PRODUCES_THREE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Fixed(WHITE_THREE))],
        ..producer(true, false)
    }],
    ..CardRules::EMPTY
};
const ANIMATE: AnimationSpec = AnimationSpec {
    artifact: false,
    creature_types: AnimationCreatureTypes::Unchanged,
    base: Some((2, 2)),
    keywords: Keywords::NONE,
    duration: AnimationDuration::EndOfTurn,
};

fn ready(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::PayCosts { .. }
            )
        });
    }
    panic!("source mana scenario did not reach its next decision");
}

fn quiet(game: &mut Game) {
    ready(game, |game| {
        game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
            && game.state.pending_triggers.is_empty()
    });
}

fn generate(game: &mut Game, source: CardId) {
    choose(
        game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == source && *production == WHITE_TWO),
    );
}

fn creature_mana_for_cast(game: &Game, card: CardId) -> u64 {
    game.state
        .stack
        .iter()
        .find(|spell| {
            spell.kind == StackKind::Spell && spell.source.is_some_and(|source| source.id == card)
        })
        .unwrap()
        .actual_cast_event()
        .unwrap()
        .creature_mana_spent
}

#[test]
fn creature_mana_receipt_uses_exact_granted_producers_and_restricts_spending() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &RALLY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other_ally = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let instant = put(&mut game, player, "Opt", Zone::Hand);
    let creature = put(&mut game, player, "Hill Giant", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    assert!(game.keywords(source).contains(Keywords::VIGILANCE));
    assert!(game.keywords(ally).contains(Keywords::VIGILANCE));
    assert!(!game.keywords(opponent).contains(Keywords::VIGILANCE));
    let grantor = game.object_ref(source);
    let tap = |card, production| Action::TapGrantedMana {
        card,
        grantor,
        production,
    };
    reject(&mut game, tap(opponent, WHITE_ONE));
    let mut sick = game.clone();
    sick.state.objects[ally as usize].summoning_sick = true;
    reject(&mut sick, tap(ally, WHITE_ONE));

    let blue = [0, 1, 0, 0, 0, 0];
    act(&mut game, tap(source, blue));
    act(&mut game, tap(ally, WHITE_ONE));
    act(&mut game, tap(other_ally, WHITE_ONE));
    reject(&mut game, Action::AnnounceCast { card: instant });
    for lot in game.observe(player).mana_lots {
        assert!(lot.creature_source);
        assert_eq!(lot.restriction, ManaRestrictionView::CreatureSpells);
    }
    cast(&mut game, creature, None);
    assert_eq!(creature_mana_for_cast(&game, creature), 3);
    let paid = game
        .state
        .stack
        .iter()
        .find(|spell| spell.kind == StackKind::Spell)
        .unwrap()
        .mana_provenance
        .as_ref()
        .unwrap();
    for producer in [source, ally, other_ally] {
        assert!(
            paid.sources.iter().any(|receipt| {
                receipt.source == game.object_ref(producer) && receipt.amount == 1
            })
        );
    }
    quiet(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn creature_mana_receipt_freezes_production_and_follows_the_chosen_amount() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RALLY),
        (card("Short Bow"), &PRODUCES_THREE),
    ]);
    let player = Player::P0;
    for creature_at_production in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [3, 0, 0, 1, 0, 0];
        put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let producer = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
        let object = game.object_ref(producer);
        if creature_at_production {
            game.change_object_form(
                object,
                ANIMATE,
                characteristic_layers::AnimationTypeMode::AddCreature,
            );
        }
        choose(&mut game, |action| {
            matches!(action,
                Action::ActivateMana { card, production, .. } if *card == producer && *production == WHITE_THREE
            )
        });
        if creature_at_production {
            game.move_object(producer, Zone::Exile);
        } else {
            game.change_object_form(
                object,
                ANIMATE,
                characteristic_layers::AnimationTypeMode::AddCreature,
            );
        }
        assert_eq!(
            game.mana_lots(player)[0].quality.creature_source,
            creature_at_production
        );
        act(&mut game, Action::AnnounceCast { card: spell });
        pay(&mut game);
        if !creature_at_production {
            assert_eq!(creature_mana_for_cast(&game, spell), 0);
            quiet(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            continue;
        }
        assert_eq!(game.state.pending, Pending::ManaLotSpend { player });
        let saved = game.snapshot();
        for amount in [2, 3] {
            let mut raw = game.clone();
            let mut indexed = game.clone();
            let spend = Action::ChooseManaLotSpend { amount };
            let index = game
                .legal_actions()
                .iter()
                .position(|a| a == &spend)
                .unwrap();
            indexed.apply_index(player, game.revision(), index).unwrap();
            act(&mut raw, spend);
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert_eq!(creature_mana_for_cast(&raw, spell), u64::from(amount));
            quiet(&mut raw);
            assert_eq!(
                raw.state.players[player.index()].cards_drawn_this_turn,
                u64::from(amount == 3)
            );
            indexed.restore(&saved).unwrap();
            assert_eq!(indexed.snapshot(), saved);
        }
    }
}

#[test]
fn creature_mana_receipt_excludes_convoke_and_unspent_creature_mana() {
    const CONVOKE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ConvokeCreatureSpells],
        }],
        ..CardRules::EMPTY
    };
    const LIVING_PRODUCER: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        ..PRODUCES_THREE
    };
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RALLY),
        (card("Short Bow"), &CONVOKE),
        (card("Llanowar Elves"), &LIVING_PRODUCER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    let producer = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let convokers =
        std::array::from_fn::<_, 3, _>(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    let spell = put(&mut game, player, "Hill Giant", Zone::Hand);
    choose(&mut game, |action| {
        matches!(action,
            Action::ActivateMana { card, production, .. } if *card == producer && *production == WHITE_THREE
        )
    });
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::BeginConvoke);
    for card in convokers {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Generic,
            },
        );
    }
    pay(&mut game);
    assert_eq!(creature_mana_for_cast(&game, spell), 0);
    assert_eq!(game.state.players[player.index()].mana[0], 3);
    quiet(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn source_trigger_uses_the_chosen_lot_and_replays_the_payment_without_duplicating_it() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let player = Player::P1;
    let mut parent = scenario(player);
    parent.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    let source = put(&mut parent, player, "Short Bow", Zone::Battlefield);
    let source_ref = parent.object_ref(source);
    generate(&mut parent, source);
    let spell = put(&mut parent, player, "Healer's Hawk", Zone::Hand);
    act(&mut parent, Action::AnnounceCast { card: spell });
    pay(&mut parent);
    assert_eq!(parent.state.pending, Pending::ManaLotSpend { player });
    assert!(parent.state.pending_triggers.is_empty());
    assert_eq!(
        parent.state.players[player.index()].spells_cast_this_turn,
        0
    );
    let chosen = Action::ChooseManaLotSpend { amount: 1 };
    let ordinary = Action::ChooseManaLotSpend { amount: 0 };
    assert!(parent.legal_actions().contains(&ordinary));
    let index = parent
        .legal_actions()
        .iter()
        .position(|action| *action == chosen)
        .unwrap();
    let revision = parent.revision();
    let saved = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut unspent = parent.clone();
    drop(parent);

    act(&mut raw, chosen.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let cast = raw
        .state
        .stack
        .iter()
        .find(|packet| packet.kind == StackKind::Spell)
        .unwrap();
    assert_eq!(
        cast.mana_provenance.as_ref().unwrap().sources.as_slice(),
        &[ManaSourcePayment {
            source: source_ref,
            amount: 1,
            cave: false
        }]
    );
    quiet(&mut raw);
    quiet(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.state.players[player.index()].life, 21);
    assert_eq!(raw.observe(player).mana_lots[0].amounts[0], 1);

    act(&mut unspent, ordinary);
    quiet(&mut unspent);
    assert_eq!(unspent.state.players[player.index()].life, 20);
    assert_eq!(unspent.observe(player).mana_lots[0].amounts[0], 2);
    indexed.restore(&saved).unwrap();
    act(&mut indexed, chosen);
    quiet(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
}

#[test]
fn mana_activated_during_announcement_triggers_once_for_two_units_and_not_for_an_instant() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let spell = put(&mut game, player, "Bishop's Soldier", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    generate(&mut game, source);
    pay(&mut game);
    quiet(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);

    game.untap_objects(&[source], untap_rules::UntapCause::Effect);
    let instant = put(&mut game, player, "Disenchant", Zone::Hand);
    generate(&mut game, source);
    cast(&mut game, instant, Some(Target::Card(source)));
    quiet(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}

#[test]
fn producer_identity_survives_an_acquired_ability_and_rejects_a_new_incarnation() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let player = Player::P0;
    for blink in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let source = put(&mut game, player, "Plains", Zone::Battlefield);
        let old_ref = game.object_ref(source);
        act(&mut game, Action::TapMana { card: source });
        assert_eq!(game.mana_lots(player)[0].quality.producer, Some(old_ref));
        if blink {
            game.move_object(source, Zone::Hand);
            game.move_object(source, Zone::Battlefield);
        }
        let current = game.object_ref(source);
        game.apply_temporary_copy(
            current,
            CopyRecipe::new(card("Short Bow")),
            CopyDeadline::EndOfTurn,
        );
        let spell = put(&mut game, player, "Healer's Hawk", Zone::Hand);
        cast(&mut game, spell, None);
        quiet(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if blink { 20 } else { 21 }
        );
    }
}

const CAVE: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[producer(false, true)],
    ..CardRules::EMPTY
};
const CAVE_ENTRY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::CaveManaSpent,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn self_entry_counts_each_cave_unit_spent_even_after_the_producer_is_sacrificed() {
    let _fixture = fixture_rules::activate(&[
        (card("Captivating Cave"), &CAVE),
        (card("Goldvein Pick"), &CAVE_ENTRY),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let cave = put(&mut game, player, "Captivating Cave", Zone::Battlefield);
    let reference = game.object_ref(cave);
    generate(&mut game, cave);
    assert_eq!(game.object_view(cave).zone, Zone::Graveyard);
    let pool = game.observe(player).mana_lots;
    assert_eq!(pool[0].producer, Some(reference));
    assert!(pool[0].cave_source);
    assert_eq!(pool[0].amounts, WHITE_TWO);
    let spell = put(&mut game, player, "Goldvein Pick", Zone::Hand);
    cast(&mut game, spell, None);
    quiet(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].life, 22);

    game.move_object(spell, Zone::Hand);
    game.move_object(spell, Zone::Battlefield);
    quiet(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}

const COPY_SOURCE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCastUsingSourceMana(CastFilter::Permanent),
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: 0,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::CopyTargetsFromCastSpell],
    }],
    ..SOURCE
};

#[test]
fn cast_mana_observer_copies_frozen_spell_characteristics_after_a_counter() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &COPY_SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let source = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let recipient = put(&mut game, player, "Forest", Zone::Battlefield);
    let reference = game.object_ref(recipient);
    let response = put(&mut game, player.other(), "Essence Scatter", Zone::Hand);
    let spell = put(&mut game, player, "Healer's Hawk", Zone::Hand);
    generate(&mut game, source);
    cast(&mut game, spell, None);
    ready(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    ready(&mut game, |game| {
        game.state.pending == Pending::Priority
            && game.actor() == Some(player.other())
            && game.state.stack.len() == 2
    });
    cast(&mut game, response, Some(Target::Spell(spell)));
    quiet(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    let copy = game.object_view(recipient);
    assert_eq!(copy.reference, reference);
    assert_eq!(copy.card, card("Healer's Hawk"));
    assert_eq!(stats(&game, recipient), (1, 1));
    assert!(copy.keywords.contains(Keywords::FLYING));
    assert!(game.expire_temporary_copies(true));
    assert_eq!(game.object_view(recipient).card, Card::Forest);
}

#[test]
fn neutral_sources_spend_automatically_without_exposing_a_hidden_observer() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let p = Player::P0;
    let mut worlds = Vec::new();
    for hidden in ["Short Bow", "Goldvein Pick"] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        for _ in 0..2 {
            let land = put(&mut g, p, "Plains", Zone::Battlefield);
            act(&mut g, Action::TapMana { card: land });
        }
        put(&mut g, p.other(), hidden, Zone::Hand);
        assert_eq!(g.mana_lots(p).len(), 2);
        let spell = put(&mut g, p, "Healer's Hawk", Zone::Hand);
        cast(&mut g, spell, None);
        assert_ne!(g.state.pending, Pending::ManaLotSpend { player: p });
        assert_eq!(g.mana_lots(p).len(), 1);
        assert!(g.observe(p).mana_lots.is_empty());
        worlds.push(serde_json::to_value(g.observe(p)).unwrap());
    }
    assert_eq!(worlds[0], worlds[1]);
}

const PAID_ABILITY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ..producer(false, false)
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_public_source_remains_a_choice_when_paying_an_unrelated_activated_ability() {
    let _fixture = fixture_rules::activate(&[
        (card("Short Bow"), &SOURCE),
        (card("Goldvein Pick"), &PAID_ABILITY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let land = put(&mut g, p, "Plains", Zone::Battlefield);
    let source = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let payer = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: land });
    generate(&mut g, source);
    act(
        &mut g,
        Action::Activate {
            card: payer,
            ability: 0,
            target: None,
            payment: [1, 0, 0, 0, 0, 0],
            counter_payment: Counters::default(),
        },
    );
    let range = g.observe(p).mana_lot_spend.unwrap();
    assert_eq!((range.minimum, range.maximum), (0, 1));
    assert_eq!(g.observe(p).mana_lots[0].lot, range.lot);
    assert_eq!(g.observe(p).mana_lots[0].producer, Some(g.object_ref(land)));
    assert!(g.observe(p.other()).mana_lot_spend.is_none());
    act(&mut g, Action::ChooseManaLotSpend { amount: 1 });
    quiet(&mut g);
    assert_eq!(g.observe(p).mana_lots[0].amounts, WHITE_TWO);
}

#[test]
fn a_cave_payment_branches_after_public_announcement_and_survives_unrelated_spending() {
    let _fixture = fixture_rules::activate(&[
        (card("Captivating Cave"), &CAVE),
        (card("Goldvein Pick"), &CAVE_ENTRY),
    ]);
    let p = Player::P0;
    let mut parent = scenario(p);
    parent.state.players[p.index()].mana = WHITE_TWO;
    let source = put(&mut parent, p, "Captivating Cave", Zone::Battlefield);
    let spell = put(&mut parent, p, "Goldvein Pick", Zone::Hand);
    let unrelated = put(&mut parent, p, "Short Bow", Zone::Hand);
    generate(&mut parent, source);
    let mut preserve = parent.clone();
    cast(&mut preserve, unrelated, None);
    assert_eq!(preserve.state.pending, Pending::ManaLotSpend { player: p });
    let mut spend_cave = preserve.clone();
    let maximum = spend_cave.observe(p).mana_lot_spend.unwrap().maximum;
    assert!(maximum > 0);
    act(
        &mut spend_cave,
        Action::ChooseManaLotSpend { amount: maximum },
    );
    let remaining = 2 - maximum;
    assert_eq!(
        spend_cave
            .observe(p)
            .mana_lots
            .iter()
            .map(|lot| lot.amounts[0])
            .sum::<u32>(),
        remaining,
    );
    act(&mut preserve, Action::ChooseManaLotSpend { amount: 0 });
    assert_eq!(preserve.observe(p).mana_lots[0].amounts, WHITE_TWO);

    assert!(
        !parent
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::Cast { card, .. } if *card == spell))
    );
    act(&mut parent, Action::AnnounceCast { card: spell });
    assert_eq!(
        parent
            .observe(p.other())
            .announcing
            .as_ref()
            .unwrap()
            .source
            .unwrap()
            .card,
        card("Goldvein Pick")
    );
    pay(&mut parent);
    for amount in [0, 1, 2] {
        let mut branch = parent.clone();
        act(&mut branch, Action::ChooseManaLotSpend { amount });
        quiet(&mut branch);
        assert_eq!(
            branch.state.players[p.index()].life,
            20 + i128::from(amount)
        );
    }
}

const TAGGED: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(WHITE_TWO),
            quality: &ManaQuality {
                restriction: ManaRestriction::CreatureSpells,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..producer(true, false)
    }],
    ..CardRules::EMPTY
};

#[test]
fn equivalent_tagged_producers_share_one_spending_choice_and_keep_exact_receipts() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &TAGGED)]);
    let p = Player::P0;
    for ordinary in [0, 1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [ordinary, 0, 0, 0, 0, 0];
        let first = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let second = put(&mut g, p, "Short Bow", Zone::Battlefield);
        generate(&mut g, first);
        generate(&mut g, second);
        let lots = g.observe(p).mana_lots;
        assert_eq!(lots.len(), 1);
        assert_eq!(lots[0].amounts[0], 4);
        assert_eq!(lots[0].restriction, ManaRestrictionView::CreatureSpells);
        assert_eq!(g.mana_lots(p).len(), 2);
        let spell = put(&mut g, p, "Healer's Hawk", Zone::Hand);
        cast(&mut g, spell, None);
        assert_eq!(
            matches!(g.state.pending, Pending::ManaLotSpend { .. }),
            ordinary > 0
        );
        if ordinary > 0 {
            let range = g.observe(p).mana_lot_spend.unwrap();
            assert_eq!((range.minimum, range.maximum), (0, 1));
            act(&mut g, Action::ChooseManaLotSpend { amount: 1 });
        }
        let paid = g
            .state
            .stack
            .last()
            .unwrap()
            .mana_provenance
            .as_ref()
            .unwrap();
        assert_eq!(
            paid.sources.as_slice(),
            &[ManaSourcePayment {
                source: g.object_ref(second),
                amount: 1,
                cave: false,
            }]
        );
        assert_eq!(g.observe(p).mana_lots[0].amounts[0], 3);
    }
}

#[test]
fn neutral_exact_producer_rows_share_one_funding_allocation() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    for _ in 0..12 {
        let land = put(&mut game, player, "Plains", Zone::Battlefield);
        act(&mut game, Action::TapMana { card: land });
    }
    let lots = game.mana_lots(player);
    assert_eq!(lots.len(), 12);
    assert_eq!(game.observe(player).mana_lots.len(), 12);
    assert!(game.funding_lot_key(lots).is_empty());
    let mut plans = Vec::new();
    mana_lots::visit_allocations(
        &game,
        [12, 0, 0, 0, 0, 0],
        lots,
        mana_lots::Purpose::Other,
        [6, 0, 0, 0, 0, 0],
        |allocation| plans.push(allocation),
    );
    assert_eq!(plans.len(), 1);
    assert_eq!(plans[0].iter().map(|amount| amount[0]).sum::<u64>(), 6);
    assert_eq!(plans[0].len(), 12);
}

#[test]
fn neutral_producer_rows_offer_one_converter_action_and_replay_its_payment() {
    let player = Player::P0;
    let mut parent = scenario(player);
    parent.state.players[player.index()].mana = [0; 6];
    for _ in 0..8 {
        let land = put(&mut parent, player, "Plains", Zone::Battlefield);
        act(&mut parent, Action::TapMana { card: land });
    }
    let converter = put(&mut parent, player, "Crystal Grotto", Zone::Battlefield);
    let spell = put(&mut parent, player, "Shock", Zone::Hand);
    act(&mut parent, Action::AnnounceCast { card: spell });
    act(
        &mut parent,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if parent.legal_actions().contains(&Action::FinishTargets) {
        act(&mut parent, Action::FinishTargets);
    }
    let actions = parent.legal_actions();
    let mut conversion = actions.iter().enumerate().filter(|(_, action)| {
        matches!(
            action,
            Action::ActivateMana {
                card,
                payment: [1, 0, 0, 0, 0, 0],
                production: [0, 0, 0, 1, 0, 0],
                ..
            } if *card == converter
        )
    });
    let (index, action) = conversion.next().expect("one viable converter action");
    assert!(conversion.next().is_none());

    let revision = parent.revision();
    let before = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    act(&mut raw, action.clone());
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.state.players[player.index()].mana, [7, 0, 0, 1, 0, 0]);
    pay(&mut raw);
    quiet(&mut raw);
    assert_eq!(raw.state.players[player.other().index()].life, 18);
    indexed.restore(&before).unwrap();
    act(&mut indexed, action.clone());
    pay(&mut indexed);
    quiet(&mut indexed);
    assert_eq!(raw.snapshot(), indexed.snapshot());
}

#[test]
fn spending_before_a_transform_can_preserve_its_exact_producer() {
    const FRONT: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 0, 0,
            ]))],
            ..producer(true, false)
        }],
        ..CardRules::EMPTY
    };
    let front = card("Braided Net");
    let back = front.back_face().unwrap();
    let _fixture = fixture_rules::activate(&[(front, &FRONT), (back, &SOURCE)]);
    let player = Player::P0;
    for produce_from_front in [false, true] {
        let mut parent = scenario(player);
        parent.state.players[player.index()].mana = [0; 6];
        let ordinary = put(&mut parent, player, "Plains", Zone::Battlefield);
        let source = spawn(&mut parent, player, front, Zone::Battlefield);
        let source_ref = parent.object_ref(source);
        let creature = put(&mut parent, player, "Bear Cub", Zone::Battlefield);
        act(&mut parent, Action::TapMana { card: ordinary });
        let producer = if produce_from_front {
            choose(
                &mut parent,
                |a| matches!(a, Action::ActivateMana { card, .. } if *card == source),
            );
            source_ref
        } else {
            let land = put(&mut parent, player, "Plains", Zone::Battlefield);
            act(&mut parent, Action::TapMana { card: land });
            parent.object_ref(land)
        };
        let spell = put(&mut parent, player, "Acrobatic Leap", Zone::Hand);
        cast(&mut parent, spell, Some(Target::Card(creature)));
        assert!(parent.state.cast_sources.is_empty());
        let public = parent.observe(player);
        let spend = public.mana_lot_spend.unwrap();
        assert_eq!((spend.minimum, spend.maximum), (0, 1));
        assert_eq!(
            public.mana_lots[0].producer,
            Some(parent.object_ref(ordinary))
        );
        assert_eq!(public.mana_lots[1].producer, Some(producer));
        for spend_land in [0, 1] {
            let mut branch = parent.clone();
            act(
                &mut branch,
                Action::ChooseManaLotSpend { amount: spend_land },
            );
            quiet(&mut branch);
            branch.transform_permanent(source_ref);
            assert_eq!(branch.object_ref(source), source_ref);
            assert_eq!(branch.object_view(source).card, back);
            if !produce_from_front {
                branch.apply_temporary_copy(
                    producer,
                    CopyRecipe::new(back),
                    CopyDeadline::EndOfTurn,
                );
            }
            let spell = put(&mut branch, player, "Healer's Hawk", Zone::Hand);
            cast(&mut branch, spell, None);
            quiet(&mut branch);
            assert_eq!(
                branch.state.players[player.index()].life,
                if spend_land == 1 { 21 } else { 20 }
            );
        }
    }
}

#[test]
fn a_pending_public_copy_can_preserve_its_producers_mana_for_the_copied_ability() {
    const COPY_RECIPIENT: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[
            producer(true, false),
            ActivatedAbility {
                program: &[
                    Instruction::ChooseObjects {
                        kind: EffectChoiceKind::RememberPermanents {
                            require_battlefield_source: true,
                        },
                        players: PlayerSet::Controller,
                        filter: SacrificeFilter {
                            keywords: Keywords::NONE,
                            source_only: false,
                            kinds: 0,
                            nonland: true,
                            other: true,
                            tokens: None,
                            artifact_enchantment_or_token: false,
                            subtype: None,
                        },
                        amount: 1,
                        optional_skip: Some(1),
                    },
                    Instruction::CopySourceFromRememberedPermanent,
                ],
                ..producer(false, false)
            },
        ],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (card("Short Bow"), &SOURCE),
        (card("Hill Giant"), &COPY_RECIPIENT),
    ]);
    let player = Player::P0;
    let mut parent = scenario(player);
    parent.state.players[player.index()].mana = [0; 6];
    let land = put(&mut parent, player, "Plains", Zone::Battlefield);
    let other = put(&mut parent, player, "Bear Cub", Zone::Battlefield);
    let copy_from = put(&mut parent, player, "Short Bow", Zone::Battlefield);
    let source = put(&mut parent, player, "Hill Giant", Zone::Battlefield);
    let producer = parent.object_ref(source);
    act(&mut parent, Action::TapMana { card: land });
    generate(&mut parent, source);
    act(
        &mut parent,
        Action::AnnounceActivate {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(parent.state.pending, Pending::PayCosts { .. }) {
        pay(&mut parent);
    }
    let instant = put(&mut parent, player, "Acrobatic Leap", Zone::Hand);
    cast(&mut parent, instant, Some(Target::Card(other)));
    let public = parent.observe(player);
    assert_eq!(public.mana_lots[0].producer, Some(parent.object_ref(land)));
    assert_eq!(public.mana_lots[1].producer, Some(producer));
    let spend = public.mana_lot_spend.unwrap();
    assert_eq!((spend.minimum, spend.maximum), (0, 1));

    for spend_land in [0, 1] {
        let mut branch = parent.clone();
        act(
            &mut branch,
            Action::ChooseManaLotSpend { amount: spend_land },
        );
        let choose_copy = Action::ChooseEffectObject {
            object: branch.object_ref(copy_from),
        };
        ready(&mut branch, |game| {
            game.legal_actions().contains(&choose_copy)
        });
        act(&mut branch, choose_copy);
        quiet(&mut branch);
        assert_eq!(branch.object_view(source).reference, producer);
        assert_eq!(branch.object_view(source).card, card("Short Bow"));

        let spell = put(&mut branch, player, "Healer's Hawk", Zone::Hand);
        cast(&mut branch, spell, None);
        if spend_land == 1 {
            assert_ne!(branch.state.pending, Pending::ManaLotSpend { player });
        } else {
            act(&mut branch, Action::ChooseManaLotSpend { amount: 1 });
        }
        quiet(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            if spend_land == 1 { 21 } else { 20 }
        );
    }
}

#[test]
fn a_targeted_copy_can_observe_its_recipients_retained_mana() {
    const PRODUCER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[producer(true, false)],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (card("Short Bow"), &SOURCE),
        (card("Goldvein Pick"), &PRODUCER),
    ]);
    let player = Player::P0;
    let mut parent = scenario(player);
    parent.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let shuri = put(
        &mut parent,
        player,
        "Shuri, Wakandan Inventor",
        Zone::Battlefield,
    );
    let land = put(&mut parent, player, "Plains", Zone::Battlefield);
    let from = put(&mut parent, player, "Short Bow", Zone::Battlefield);
    let recipient = put(&mut parent, player, "Goldvein Pick", Zone::Battlefield);
    let exact = parent.object_ref(recipient);
    act(
        &mut parent,
        Action::AnnounceActivate {
            card: shuri,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for target in [recipient, from] {
        act(
            &mut parent,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    if parent.legal_actions().contains(&Action::FinishTargets) {
        act(&mut parent, Action::FinishTargets);
    }
    pay(&mut parent);

    act(&mut parent, Action::TapMana { card: land });
    generate(&mut parent, recipient);
    let spell = put(&mut parent, player, "Acrobatic Leap", Zone::Hand);
    cast(&mut parent, spell, Some(Target::Card(shuri)));
    assert_eq!(parent.state.pending, Pending::ManaLotSpend { player });
    assert_eq!(parent.observe(player).mana_lots[1].producer, Some(exact));

    for spend_land in [0, 1] {
        let mut branch = parent.clone();
        act(
            &mut branch,
            Action::ChooseManaLotSpend { amount: spend_land },
        );
        quiet(&mut branch);
        assert_eq!(branch.object_view(recipient).reference, exact);
        assert_eq!(branch.object_view(recipient).card, card("Short Bow"));
        let spell = put(&mut branch, player, "Healer's Hawk", Zone::Hand);
        cast(&mut branch, spell, None);
        if spend_land == 0 {
            act(&mut branch, Action::ChooseManaLotSpend { amount: 1 });
        }
        quiet(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            if spend_land == 1 { 21 } else { 20 }
        );
    }
}

#[test]
fn guided_converter_keeps_exact_producer_choices_without_duplicate_actions() {
    let _fixture = fixture_rules::activate(&[(card("Short Bow"), &SOURCE)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    parent.state.players[player.index()].mana = [0; 6];
    put(&mut parent, player, "Short Bow", Zone::Battlefield);
    let lands: Vec<_> = (0..8)
        .map(|_| {
            let land = put(&mut parent, player, "Plains", Zone::Battlefield);
            act(&mut parent, Action::TapMana { card: land });
            parent.object_ref(land)
        })
        .collect();
    assert_eq!(parent.observe(player).mana_lots.len(), lands.len());
    let converter = put(&mut parent, player, "Crystal Grotto", Zone::Battlefield);
    let spell = put(&mut parent, player, "Shock", Zone::Hand);
    act(&mut parent, Action::AnnounceCast { card: spell });
    act(
        &mut parent,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if parent.legal_actions().contains(&Action::FinishTargets) {
        act(&mut parent, Action::FinishTargets);
    }
    let actions = parent.legal_actions();
    let mut matches = actions.iter().enumerate().filter(|(_, action)| {
        matches!(action,
            Action::ActivateMana {
                card,
                payment: [1, 0, 0, 0, 0, 0],
                production: [0, 0, 0, 1, 0, 0],
                ..
            } if *card == converter
        )
    });
    let (index, action) = matches.next().unwrap();
    assert!(matches.next().is_none());
    let mut indexed = parent.clone();
    act(&mut parent, action.clone());
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    let saved = parent.snapshot();
    assert_eq!(saved, indexed.snapshot());

    for row in 0..2 {
        let mut branch = parent.clone();
        for (step, land) in lands.iter().take(row + 1).enumerate() {
            let view = branch.observe(player);
            let choice = view.mana_lot_spend.unwrap();
            assert_eq!((choice.minimum, choice.maximum), (0, 1));
            assert_eq!(view.mana_lots[choice.lot].producer, Some(*land));
            act(
                &mut branch,
                Action::ChooseManaLotSpend {
                    amount: u32::from(row == step),
                },
            );
        }
        assert_eq!(
            branch.state.players[player.index()].mana,
            [7, 0, 0, 1, 0, 0]
        );
        assert!(
            !branch
                .mana_lots(player)
                .iter()
                .any(|lot| lot.quality.producer == Some(lands[row]))
        );
        assert!(
            branch
                .mana_lots(player)
                .iter()
                .any(|lot| lot.quality.producer == Some(lands[1 - row]))
        );
        pay(&mut branch);
        quiet(&mut branch);
        assert_eq!(branch.state.players[player.other().index()].life, 18);
        indexed.restore(&saved).unwrap();
    }
}
