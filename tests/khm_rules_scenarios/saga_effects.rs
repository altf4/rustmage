//! Resolution-created damage replacements and selections made by Saga chapters.
#[path = "saga_effects_harald.rs"]
mod harald;
#[path = "saga_effects_invasion.rs"]
mod invasion;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const CHOOSE_CREATURE: Instruction = Instruction::ChooseObjects {
    kind: EffectChoiceKind::RememberPermanents {
        require_battlefield_source: false,
    },
    players: PlayerSet::Controller,
    filter: SacrificeFilter {
        source_only: false,
        kinds: 1,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
        keywords: Keywords::NONE,
    },
    amount: 1,
    optional_skip: None,
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            CHOOSE_CREATURE,
            Instruction::RedirectControlledCreatureDamageToRememberedUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const RECEIVER: CardRules = CardRules {
    effect: Effect::Creature(1, 15),
    keywords: Keywords::PREVENT_COMBAT_TO,
    ..CardRules::EMPTY
};
const LEND: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1)),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Opponent,
        }],
    ),
    ..CardRules::EMPTY
};
const BLINK: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::ReturnGraveyardTargetsWithCreatureTypesAndCounter {
                types: &["Angel", "Warrior"],
                counter: CounterKind::Flying,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const ENTRY_WITNESS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherSubtypeEntersYou("Angel"),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn reach(g: &mut Game, action: &Action) {
    for _ in 0..32 {
        if g.legal_actions().contains(action) {
            return;
        }
        assert_eq!(g.state.pending, Pending::Priority, "missing {action:?}");
        act(g, Action::Pass);
    }
    panic!("missing {action:?}");
}
fn choose_object(g: &Game, id: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(id),
    }
}
fn install(g: &mut Game, recipient: CardId) -> CardId {
    let controller = g.actor().unwrap();
    let source = put(g, controller, "Divination", Zone::Hand);
    cast(g, source, None);
    let choice = choose_object(g, recipient);
    reach(g, &choice);
    act(g, choice);
    settle(g);
    source
}
fn shock(g: &mut Game, recipient: Target) {
    let actor = g.actor().unwrap();
    let spell = put(g, actor, "Shock", Zone::Hand);
    cast(g, spell, Some(recipient));
    settle(g);
}

#[test]
fn the_fixed_recipient_can_change_control_while_newly_controlled_creatures_receive_protection() {
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &REDIRECT),
        (Card::from_name("Hill Giant").unwrap(), &RECEIVER),
        (Card::from_name("Giant Growth").unwrap(), &LEND),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let receiver = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let former = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, source, None);
    let choose_receiver = choose_object(&g, receiver);
    reach(&mut g, &choose_receiver);
    let ineligible = choose_object(&g, foreign);
    reject(&mut g, ineligible);
    reject(&mut g, Action::FinishEffectChoice);
    let saved = g.snapshot();
    let mut alternate = g.clone();
    let choose_former = choose_object(&alternate, former);
    act(&mut alternate, choose_former);
    settle(&mut alternate);
    assert_eq!(
        alternate.observe(p).creature_damage_redirections[0]
            .recipient
            .card,
        former
    );
    alternate.restore(&saved).unwrap();
    let index = alternate
        .legal_actions()
        .iter()
        .position(|a| a == &choose_receiver)
        .unwrap();
    alternate
        .apply_index(p, alternate.revision(), index)
        .unwrap();
    act(&mut g, choose_receiver);
    assert_eq!(alternate.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    let live = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    for id in [receiver, former] {
        let lend = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, lend, Some(Target::Card(id)));
        settle(&mut g);
        assert_eq!(g.object_view(id).controller, p.other());
    }
    shock(&mut g, Target::Card(live));
    assert_eq!(
        (g.object_view(live).damage, g.object_view(receiver).damage),
        (0, 2)
    );
    shock(&mut g, Target::Card(former));
    assert_eq!(g.object_view(former).zone, Zone::Graveyard);
    assert_eq!(g.object_view(receiver).damage, 2);
    shock(&mut g, Target::Player(p));
    assert_eq!(g.state.players[p.index()].life, 18);
    let mut expired = g.clone();
    expired.state.step = Step::End;
    passes(&mut expired);
    assert_eq!(expired.state.active, p.other());
    assert_eq!(expired.observe(p).creature_damage_redirections.len(), 1);
    expired.state.step = Step::End;
    passes(&mut expired);
    assert_eq!(expired.state.active, p);
    assert!(expired.observe(p).creature_damage_redirections.is_empty());
    let prior = g.object_ref(receiver);
    let blink = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, blink, Some(Target::Card(receiver)));
    settle(&mut g);
    assert_ne!(g.object_ref(receiver), prior);
    shock(&mut g, Target::Card(live));
    assert_eq!(
        (g.object_view(live).damage, g.object_view(receiver).damage),
        (2, 0)
    );
}
#[test]
fn replacements_preserve_combat_and_source_and_let_the_affected_controller_order_competing_effects()
{
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &REDIRECT),
        (Card::from_name("Hill Giant").unwrap(), &RECEIVER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let shield = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let extra = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let defender = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let attacker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    install(&mut g, shield);
    let mut combat = g.clone();
    combat.state.step = Step::End;
    passes(&mut combat);
    for _ in 0..20 {
        if combat
            .legal_actions()
            .contains(&Action::Attack { card: attacker })
        {
            break;
        }
        act(&mut combat, Action::Pass);
    }
    act(&mut combat, Action::Attack { card: attacker });
    act(&mut combat, Action::FinishAttackers);
    passes(&mut combat);
    act(
        &mut combat,
        Action::Block {
            blocker: defender,
            attacker,
        },
    );
    act(&mut combat, Action::FinishBlockers);
    passes(&mut combat);
    assert_eq!(combat.object_view(defender).damage, 0);
    assert_eq!(combat.object_view(shield).damage, 0);
    // That same protection does not prevent damage from the resolution of Shock.
    let mut ordinary = g.clone();
    shock(&mut ordinary, Target::Card(defender));
    assert_eq!(ordinary.object_view(shield).damage, 2);
    install(&mut g, extra);
    let effects = g.observe(p).creature_damage_redirections;
    let card = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, card, Some(Target::Card(defender)));
    passes(&mut g);
    let choices = g.observe(p).replacement_choice.unwrap();
    assert_eq!(choices.creature_damage_redirections, effects);
    assert_eq!(choices.damage.unwrap().source.object, card);
    assert_eq!(g.actor(), Some(p));
    let saved = g.snapshot();
    let mut other = g.clone();
    act(
        &mut g,
        Action::ChooseResolvedDamageReplacement {
            effect: effects[0].id,
        },
    );
    settle(&mut g);
    // Each effect can apply once to the very same damage event, including after redirection.
    assert_eq!(
        (g.object_view(shield).damage, g.object_view(extra).damage),
        (0, 2)
    );
    other.restore(&saved).unwrap();
    act(
        &mut other,
        Action::ChooseResolvedDamageReplacement {
            effect: effects[1].id,
        },
    );
    settle(&mut other);
    assert_eq!(
        (
            other.object_view(shield).damage,
            other.object_view(extra).damage
        ),
        (2, 0)
    );
    assert_eq!(g.object_view(defender).damage, 0);
}
#[test]
fn returned_creature_has_a_removable_flying_counter_and_independent_additional_subtypes_on_its_exact_entry()
 {
    let observer = Card::from_name("Impact Tremors").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &RETURN),
        (observer, &ENTRY_WITNESS),
        (Card::from_name("Unsummon").unwrap(), &BLINK),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, observer, Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(bear, Zone::Exile);
    stale.move_object(bear, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(stale.counter_count(bear, CounterKind::Flying), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::Flying), 1);
    assert_eq!(g.state.players[p.index()].life, 23);
    let view = g.object_view(bear);
    assert!(view.keywords.contains(Keywords::FLYING));
    for subtype in ["Bear", "Angel", "Warrior"] {
        assert!(view.has_subtype(subtype));
    }
    g.pay_counters(bear, &Counters::of(CounterKind::Flying, 1));
    assert!(!g.object_view(bear).keywords.contains(Keywords::FLYING));
    assert!(g.object_view(bear).has_subtype("Angel") && g.object_view(bear).has_subtype("Warrior"));
    let blink = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, blink, Some(Target::Card(bear)));
    settle(&mut g);
    let fresh = g.object_view(bear);
    assert!(
        fresh.has_subtype("Bear") && !fresh.has_subtype("Angel") && !fresh.has_subtype("Warrior")
    );
    assert_eq!(g.state.players[p.index()].life, 23);
}

const TREASURE: Card = Card::from_catalogue_id(5302);
const DISTINCT_TOKEN_COPIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::CopyDifferentNamedPermanents,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                source_only: false,
                kinds: 1 | 16,
                nonland: false,
                other: false,
                tokens: Some(true),
                artifact_enchantment_or_token: false,
                subtype: None,
                keywords: Keywords::NONE,
            },
            amount: 0,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
const MIXED_TOKENS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: Card::DrakeToken,
                amount: 3,
                tapped: true,
            },
            TokenGroupView {
                token: TREASURE,
                amount: 1,
                tapped: true,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const COPY_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(0)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECT: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1)),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::PROTECTION_EVERYTHING,
        }],
    ),
    ..CardRules::EMPTY
};
const TOKEN_BATCH_WITNESS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersBatchYou {
            predicate: EntryPredicate::Token,
            other: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};

fn tokens_of(game: &Game, p: Player, card: Card) -> Vec<CardId> {
    game.controlled_token_ids(p)
        .filter(|&id| game.object_view(id).card == card)
        .collect()
}
fn make_mixed_tokens(game: &mut Game, p: Player) {
    let spell = spawn(game, p, Card::GiantGrowth, Zone::Hand);
    cast(game, spell, None);
    settle(game);
}
fn copy_model(game: &mut Game, p: Player, model: CardId) -> CardId {
    let spell = spawn(game, p, Card::Shock, Zone::Hand);
    cast(game, spell, Some(Target::Card(model)));
    settle(game);
    *tokens_of(game, p, game.object_view(model).card)
        .last()
        .unwrap()
}

#[test]
fn token_copy_selection_checks_current_names_and_freezes_each_models_copiable_values() {
    let witness = Card::from_name("Impact Tremors").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &DISTINCT_TOKEN_COPIES),
        (Card::GiantGrowth, &MIXED_TOKENS),
        (Card::Shock, &COPY_ONE),
        (Card::Counterspell, &PROTECT),
        (witness, &TOKEN_BATCH_WITNESS),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    make_mixed_tokens(&mut g, p);
    let drakes = tokens_of(&g, p, Card::DrakeToken);
    assert_eq!(drakes.len(), 3);
    let treasure = tokens_of(&g, p, TREASURE)[0];
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let land_token = copy_model(&mut g, p, forest);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let bear_token = copy_model(&mut g, p, bear);
    let shield = spawn(&mut g, p, Card::Counterspell, Zone::Hand);
    cast(&mut g, shield, Some(Target::Card(bear_token)));
    settle(&mut g);
    g.add_counter(bear_token, CounterKind::PlusOne, 1);
    let aura = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(drakes[0])));
    settle(&mut g);
    assert_eq!(g.object_view(drakes[0]).name, "Legitimate Businessperson");
    act(&mut g, Action::Pass);
    let enemy_token = copy_model(&mut g, p.other(), bear);
    spawn(&mut g, p, witness, Zone::Battlefield);

    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    reach(&mut g, &Action::FinishEffectChoice);
    for id in [bear, forest, land_token, enemy_token] {
        let unavailable = choose_object(&g, id);
        reject(&mut g, unavailable);
    }
    let initial = g.state.objects.len();
    let saved = g.snapshot();
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert_eq!(none.state.objects.len(), initial);
    assert_eq!(none.state.players[p.index()].life, 20);

    let choose_drake = choose_object(&g, drakes[1]);
    act(&mut g, choose_drake);
    let mut indexed = none;
    indexed.restore(&saved).unwrap();
    let candidate = choose_object(&indexed, drakes[1]);
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &candidate)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(indexed.snapshot(), g.snapshot());
    for id in [drakes[1], drakes[2]] {
        let duplicate = choose_object(&g, id);
        reject(&mut g, duplicate);
    }
    for id in [drakes[0], treasure, bear_token] {
        let available = choose_object(&g, id);
        act(&mut g, available);
    }
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    let created: Vec<_> = g
        .observe(p)
        .objects
        .into_iter()
        .filter(|o| o.id as usize >= initial && o.zone == Zone::Battlefield && o.is_token())
        .collect();
    assert_eq!(created.len(), 4);
    assert_eq!(created.iter().filter(|o| o.card == TREASURE).count(), 1);
    assert_eq!(
        created
            .iter()
            .filter(|o| o.card == Card::DrakeToken)
            .count(),
        2
    );
    assert!(
        created
            .iter()
            .all(|o| o.owner == p && o.controller == p && !o.tapped)
    );
    assert!(
        created
            .iter()
            .filter(|o| o.card == Card::DrakeToken)
            .all(|o| o.keywords.contains(Keywords::FLYING)
                && o.name == g.object_view(drakes[1]).name)
    );
    let copy = created
        .iter()
        .find(|o| o.card == Card::GrizzlyBears)
        .unwrap();
    assert_eq!((copy.power, copy.toughness), (2, 2));
    assert!(!copy.keywords.contains(Keywords::PROTECTION_EVERYTHING));
    assert_eq!(g.counter_count(copy.id, CounterKind::PlusOne), 0);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.object_view(bear_token).power, 3);
}

#[test]
fn adding_a_token_to_the_creation_event_applies_once_across_mixed_copy_groups() {
    const EXTRA: ReplacementSpec = ReplacementSpec::AddToken(Card::SosPestToken);
    const ADDER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, EXTRA)],
        }],
        extras: &CardExtras {
            replacement_effects: &[EXTRA],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Candy Trail").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &DISTINCT_TOKEN_COPIES),
        (Card::GiantGrowth, &MIXED_TOKENS),
        (provider, &ADDER),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let empty = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, empty, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(p).count(), 0);
    make_mixed_tokens(&mut g, p);
    spawn(&mut g, p, provider, Zone::Battlefield);
    let drake = tokens_of(&g, p, Card::DrakeToken)[0];
    let treasure = tokens_of(&g, p, TREASURE)[0];
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    reach(&mut g, &Action::FinishEffectChoice);
    for id in [treasure, drake] {
        let choice = choose_object(&g, id);
        act(&mut g, choice);
    }
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert_eq!(tokens_of(&g, p, TREASURE).len(), 2);
    assert_eq!(tokens_of(&g, p, Card::DrakeToken).len(), 4);
    assert_eq!(tokens_of(&g, p, Card::SosPestToken).len(), 1);
}

const FROST_CHAPTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DamageCreaturesWithoutSubtypeAndPlaneswalkers {
                subtype: "Giant",
                amount: 4,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::SpellCastManaValueAtLeast(5),
                ability: 3,
                once: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
const ADD_LORE: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(32)),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::Lore,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const DUPLICATE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const GAIN_ONE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_sweep_hits_every_planeswalker_once_and_leaves_giant_creatures_alone() {
    const fn animate(subtype: &'static [&'static str]) -> Instruction {
        Instruction::AnimateTargets(AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Additional(subtype),
            base: Some((7, 7)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        })
    }
    const GIANT: CardRules = CardRules {
        effect: Effect::Spell(one(object(64)), &[animate(&["Giant"])]),
        ..CardRules::EMPTY
    };
    const KNIGHT: CardRules = CardRules {
        effect: Effect::Spell(one(object(64)), &[animate(&["Knight"])]),
        ..CardRules::EMPTY
    };
    let saga_card = Card::from_name("Gadwick's First Duel").unwrap();
    let _scope = fixture_rules::activate(&[
        (saga_card, &FROST_CHAPTERS),
        (Card::GiantGrowth, &GIANT),
        (Card::Shock, &KNIGHT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let survivor = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.add_counter(survivor, CounterKind::PlusOne, 3);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let walker = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    let giant_walker = put(&mut g, p, "Jace, the Perfected Mind", Zone::Battlefield);
    let knight_walker = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    for id in [walker, giant_walker, knight_walker] {
        g.add_counter(id, CounterKind::Loyalty, 8);
    }
    for (spell, recipient) in [
        (Card::GiantGrowth, giant_walker),
        (Card::Shock, knight_walker),
    ] {
        let id = spawn(&mut g, p, spell, Zone::Hand);
        cast(&mut g, id, Some(Target::Card(recipient)));
        settle(&mut g);
    }
    assert!(g.object_view(giant_walker).has_subtype("Giant"));
    assert_eq!(g.object_view(knight_walker).kinds & 65, 65);
    let saga = spawn(&mut g, p, saga_card, Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 0);
    assert_eq!(g.object_view(survivor).damage, 4);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    for id in [walker, giant_walker, knight_walker] {
        assert_eq!(g.counter_count(id, CounterKind::Loyalty), 4);
    }
    for id in [giant_walker, knight_walker] {
        assert_eq!(g.object_view(id).damage, 4);
    }
}

fn cast_lore(g: &mut Game, p: Player, saga: CardId) {
    let spell = spawn(g, p, Card::GiantGrowth, Zone::Hand);
    cast(g, spell, Some(Target::Card(saga)));
}
fn announce_light(g: &mut Game, p: Player, value: u32) {
    let spell = put(g, p, "Light Up the Night", Zone::Hand);
    act(g, Action::AnnounceCast { card: spell });
    act(g, Action::ChooseX { value });
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}
fn draw_then_discard(g: &mut Game, p: Player) {
    let before = g.state.players[p.index()].cards_drawn_this_turn;
    let drawn = *g.state.players[p.index()].library.last().unwrap();
    let discard = Action::Discard { card: drawn };
    reach(g, &discard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, before + 2);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    act(g, discard);
    settle(g);
    assert_eq!(g.object_view(drawn).zone, Zone::Graveyard);
}

#[test]
fn the_final_chapter_observes_each_actual_qualifying_cast_after_the_saga_leaves() {
    let saga_card = Card::from_name("Gadwick's First Duel").unwrap();
    let five_mana_instant = Card::from_name("Arcane Epiphany").unwrap();
    let _scope = fixture_rules::activate(&[
        (saga_card, &FROST_CHAPTERS),
        (Card::GiantGrowth, &ADD_LORE),
        (Card::Counterspell, &DUPLICATE_SPELL),
        (five_mana_instant, &GAIN_ONE),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let saga = spawn(&mut g, p, saga_card, Zone::Hand);
    cast(&mut g, saga, None);
    settle(&mut g);
    cast_lore(&mut g, p, saga);
    passes(&mut g);
    passes(&mut g);
    let scry = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(scry.len(), 3);
    assert!(g.observe(p.other()).library_choice.is_none());
    for (card, destination) in scry.iter().zip([
        LibraryDestination::Bottom,
        LibraryDestination::Top,
        LibraryDestination::Top,
    ]) {
        act(
            &mut g,
            Action::ArrangeLibrary {
                card: card.id,
                destination,
            },
        );
    }
    settle(&mut g);
    assert_eq!(
        g.state.players[p.index()].library.first(),
        Some(&scry[0].id)
    );
    cast_lore(&mut g, p, saga);
    settle(&mut g);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);
    let registrations = g.observe(p).turn_callbacks.unwrap();
    assert_eq!(registrations.len(), 1);
    assert_eq!(
        registrations[0].event,
        TurnCallbackEvent::SpellCastManaValueAtLeast(5)
    );
    let origin = g.snapshot();

    let mut below = g.clone();
    announce_light(&mut below, p, 3);
    assert_eq!(below.state.stack.len(), 1);
    settle(&mut below);
    assert_eq!(below.state.players[p.index()].cards_drawn_this_turn, 0);
    below.restore(&origin).unwrap();
    announce_light(&mut below, p, 4);
    assert_eq!(below.state.stack.len(), 2);
    draw_then_discard(&mut below, p);
    let angel = put(&mut below, p, "Serra Angel", Zone::Hand);
    cast(&mut below, angel, None);
    draw_then_discard(&mut below, p);
    assert_eq!(below.object_view(angel).zone, Zone::Battlefield);
    assert_eq!(below.state.players[p.index()].cards_drawn_this_turn, 4);

    act(&mut g, Action::Pass);
    let foreign = spawn(&mut g, p.other(), five_mana_instant, Zone::Hand);
    cast(&mut g, foreign, None);
    assert_eq!(g.state.stack.len(), 1);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    let copier = spawn(&mut g, p, Card::Counterspell, Zone::Hand);
    cast(&mut g, copier, Some(Target::Spell(foreign)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[p.index()].life, 21);
    assert_eq!(g.state.players[p.other().index()].life, 21);
    g.state.step = Step::End;
    passes(&mut g);
    assert_eq!(g.state.active, p.other());
    assert!(g.observe(p).turn_callbacks.unwrap_or_default().is_empty());
    g.state.players[p.index()].mana = [8; 6];
    act(&mut g, Action::Pass);
    let later = spawn(&mut g, p, five_mana_instant, Zone::Hand);
    cast(&mut g, later, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
}

const FALL_COUNTER: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 1 },
    targets: TargetPlan::Single(TargetSpec {
        rule: TargetRule::Creature,
        min: 0,
        max: 1,
    }),
    program: &[Instruction::PutCounters {
        subject: Subject::Targets,
        kind: CounterKind::PlusOne,
        amount: 1,
    }],
};
const FALL_EXILE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::Chapter { number: 3 },
    targets: one(TargetRule::Player {
        opponent_only: true,
    }),
    program: &[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature,
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            source_only: false,
            kinds: 1,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
            keywords: Keywords::NONE,
        },
        amount: 1,
        optional_skip: None,
    }],
};
const IMPOSTOR_CHAPTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        FALL_COUNTER,
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            ..FALL_COUNTER
        },
        FALL_EXILE,
    ],
    ..CardRules::EMPTY
};
const EXILE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(FALL_EXILE.targets, FALL_EXILE.program),
    ..CardRules::EMPTY
};
fn pick_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

#[test]
fn the_chapter_controller_breaks_ties_for_the_targeted_opponents_current_signed_power() {
    const PROTECTED: CardRules = CardRules {
        effect: Effect::Creature(-2, 7),
        keywords: Keywords::PROTECTION_EVERYTHING,
        ..CardRules::EMPTY
    };
    const HEXPROOF: CardRules = CardRules {
        effect: Effect::Creature(-5, 7),
        keywords: Keywords::HEXPROOF,
        ..CardRules::EMPTY
    };
    const WEAKEST: CardRules = CardRules {
        effect: Effect::Creature(-8, 7),
        ..CardRules::EMPTY
    };
    const PUMP: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::Grow {
                subject: Subject::Targets,
                power: 3,
                toughness: 0,
            }],
        ),
        ..CardRules::EMPTY
    };
    let saga_card = Card::from_name("Gadwick's First Duel").unwrap();
    let lions = Card::from_name("Savannah Lions").unwrap();
    let _scope = fixture_rules::activate(&[
        (saga_card, &IMPOSTOR_CHAPTERS),
        (Card::GiantGrowth, &ADD_LORE),
        (Card::GrizzlyBears, &PROTECTED),
        (lions, &HEXPROOF),
        (Card::LlanowarElves, &WEAKEST),
        (Card::Shock, &PUMP),
        (Card::Divination, &EXILE_SPELL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let protected = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let hexproof = spawn(&mut g, p.other(), lions, Zone::Battlefield);
    let weak = spawn(&mut g, p.other(), Card::LlanowarElves, Zone::Battlefield);
    let saga = spawn(&mut g, p, saga_card, Zone::Hand);
    cast(&mut g, saga, None);
    passes(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(skip.counter_count(weak, CounterKind::PlusOne), 0);
    for id in [protected, hexproof] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    pick_target(&mut g, Target::Card(weak));
    settle(&mut g);
    assert_eq!(g.counter_count(weak, CounterKind::PlusOne), 1);
    cast_lore(&mut g, p, saga);
    passes(&mut g);
    pick_target(&mut g, Target::Card(own));
    settle(&mut g);
    assert_eq!(g.counter_count(own, CounterKind::PlusOne), 1);
    cast_lore(&mut g, p, saga);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    pick_target(&mut g, Target::Player(p.other()));
    let chapter_targets = &g.state.stack.last().unwrap().targets;
    assert_eq!(chapter_targets.len(), 1);
    assert_eq!(chapter_targets[0].target, Target::Player(p.other()));

    let mut invalid = g.clone();
    if invalid.actor() != Some(p.other()) {
        act(&mut invalid, Action::Pass);
    }
    let shield = put(&mut invalid, p.other(), "Surge of Salvation", Zone::Hand);
    cast(&mut invalid, shield, None);
    settle(&mut invalid);
    for id in [protected, hexproof, weak] {
        assert_eq!(invalid.object_view(id).zone, Zone::Battlefield);
    }
    assert_eq!(invalid.object_view(saga).zone, Zone::Graveyard);

    let exile = |game: &Game, id| Action::SelectResolutionExile {
        object: game.object_ref(id),
    };
    let protected_choice = exile(&g, protected);
    let hexproof_choice = exile(&g, hexproof);
    let mut unchanged = g.clone();
    reach(&mut unchanged, &protected_choice);
    reject(&mut unchanged, hexproof_choice.clone());
    act(&mut unchanged, protected_choice.clone());
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(protected).zone, Zone::Exile);

    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    let boost = spawn(&mut g, p.other(), Card::Shock, Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(hexproof)));
    reach(&mut g, &hexproof_choice);
    assert_eq!(g.actor(), Some(p));
    assert_eq!(
        (
            g.object_view(protected).power,
            g.object_view(hexproof).power
        ),
        (-2, -2)
    );
    for id in [weak, own] {
        let ineligible = exile(&g, id);
        reject(&mut g, ineligible);
    }
    reject(&mut g, Action::FinishEffectChoice);
    let snapshot = g.snapshot();
    let index = g
        .legal_actions()
        .iter()
        .position(|a| a == &hexproof_choice)
        .unwrap();
    let mut choose_other = g.clone();
    act(&mut choose_other, protected_choice);
    settle(&mut choose_other);
    assert_eq!(choose_other.object_view(protected).zone, Zone::Exile);
    assert_eq!(choose_other.object_view(hexproof).zone, Zone::Battlefield);
    choose_other.restore(&snapshot).unwrap();
    choose_other
        .apply_index(p, choose_other.revision(), index)
        .unwrap();
    act(&mut g, hexproof_choice);
    assert_eq!(choose_other.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(hexproof).zone, Zone::Exile);
    assert_eq!(g.object_view(protected).zone, Zone::Battlefield);
    assert_eq!(g.object_view(saga).zone, Zone::Graveyard);

    let mut empty = scenario(p.other());
    let unaffected = spawn(&mut empty, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut empty, p.other(), Card::Divination, Zone::Hand);
    cast(&mut empty, spell, Some(Target::Player(p)));
    settle(&mut empty);
    assert_eq!(empty.object_view(unaffected).zone, Zone::Battlefield);
}
