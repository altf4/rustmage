//! Damage, spell copying and linked hand exile in the Pauper benchmark.
use crate::flows::{apply_raw_and_index, choose_targets, resolve};
use crate::keywords::pass_pair;
use crate::sacrifices::pay_flashback;
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const RR: Mana = [0, 0, 0, 2, 0, 0];

const CHAIN: &str = "Lava Spike";
const STRANDS: &str = "Bandage";
const FIEND: &str = "Bear Cub";

fn rules() -> fixture_rules::Guard {
    const BURN: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[
                Instruction::damage(3),
                Instruction::MayPayCosts {
                    payer: PlayerSet::TargetOrController,
                    costs: &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Red, ChoiceColor::Red],
                    ))],
                    skip: 2,
                },
                Instruction::may_for(PlayerSet::TargetOrController, 1),
                Instruction::CopyResolvingSpell(PlayerSet::TargetOrController),
            ],
        ),
        ..CardRules::EMPTY
    };
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseColor,
                Instruction::PreventChosenColorSourceDamageThisTurn,
            ],
        ),
        extras: &CardExtras {
            flashback_additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::TapPermanents(1),
                    any: &[CostMatch::Color(ChoiceColor::White)],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            flashback_cost: Some(ManaCost::ZERO),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const EXILE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfEnters,
                targets: one(TargetRule::OPPONENT),
                program: &[Instruction::RevealTargetHandExileLinkedForReturn],
            },
            TriggeredAbility::untargeted(
                TriggerCondition::SelfLeaves,
                &[Instruction::ReturnLinkedExileToHand],
            ),
        ],
        ..CardRules::EMPTY
    };
    fixture_rules::activate(&[
        (Card::from_name(CHAIN).unwrap(), &BURN),
        (Card::from_name(STRANDS).unwrap(), &PREVENT),
        (Card::from_name(FIEND).unwrap(), &EXILE),
    ])
}

#[test]
fn chain_lightning_pays_after_damage_and_each_copy_can_be_copied() {
    let _rules = rules();
    let mut g = scenario(P);
    let spell = put(&mut g, P, CHAIN, Zone::Hand);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(Q)));
    g.state.players[Q.index()].mana = RR;
    pass_pair(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 17);
    assert_eq!(g.actor(), Some(Q));
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    let mut skip = g.clone();
    apply_raw_and_index(&mut skip, Action::DeclineResolutionMana);
    assert_eq!(skip.state.players[Q.index()].mana, RR);
    assert!(skip.state.stack.is_empty());

    apply_raw_and_index(&mut g, Action::PayResolutionMana { payment: RR });
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
    let mut skip_copy = g.clone();
    apply_raw_and_index(&mut skip_copy, Action::ChooseOptional { accept: false });
    assert!(skip_copy.state.stack.is_empty());
    assert_eq!(skip_copy.state.players[Q.index()].mana, [0; 6]);

    apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.actor(), Some(Q));
    reject(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(land),
        },
    );
    apply_raw_and_index(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    apply_raw_and_index(&mut g, Action::FinishStackTargets);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].is_copy);
    assert_eq!(g.state.stack[0].controller, Q);

    pass_pair(&mut g);
    assert_eq!(g.state.players[P.index()].life, 17);
    assert_eq!(g.actor(), Some(P));
    act(&mut g, Action::PayResolutionMana { payment: RR });
    act(&mut g, Action::ChooseOptional { accept: true });
    // Keep the inherited target instead of picking a new one.
    apply_raw_and_index(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack[0].controller, P);
    assert_eq!(g.state.stack[0].targets[0].target, Target::Player(P));
    pass_pair(&mut g);
    assert_eq!(g.state.players[P.index()].life, 14);
    act(&mut g, Action::DeclineResolutionMana);
    assert!(g.state.stack.is_empty());
}

#[test]
fn chain_lightning_uses_the_permanents_controller_and_requires_a_legal_target() {
    let _rules = rules();
    let mut g = scenario(P);
    let creature = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let mut entry = g.entry_move(creature, Zone::Battlefield, false);
    entry.controller = Q;
    g.stage_entries(vec![entry], None);
    let spell = put(&mut g, P, CHAIN, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(creature)));
    let mut removed = g.clone();
    removed.move_object(creature, Zone::Hand);
    pass_pair(&mut removed);
    assert_eq!(removed.state.pending, Pending::Priority);
    assert_eq!(removed.object_view(spell).zone, Zone::Graveyard);

    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.object_view(creature).damage, 3);
    act(&mut g, Action::PayResolutionMana { payment: RR });
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.actor(), Some(Q));
    act(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(P),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert_eq!(g.state.players[P.index()].life, 17);
    act(&mut g, Action::DeclineResolutionMana);
}

#[test]
fn strands_checks_source_color_for_each_hit_and_expires_at_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let shield = put(&mut g, P, STRANDS, Zone::Hand);
    cast(&mut g, shield, None);
    pass_pair(&mut g);
    for color in ChoiceColor::ALL {
        assert!(
            g.legal_actions()
                .contains(&Action::ChooseResolutionColor { color })
        );
    }
    apply_raw_and_index(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Red,
        },
    );
    assert_eq!(g.object_view(shield).zone, Zone::Graveyard);
    // Even a fully prevented Chain still offers the targeted player a payment.
    let burn = put(&mut g, P, CHAIN, Zone::Hand);
    cast(&mut g, burn, Some(Target::Player(Q)));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.state.players[Q.index()].life, 20);
    act(&mut g, Action::DeclineResolutionMana);
    let red = put(&mut g, Q, "Goblin Piker", Zone::Battlefield);
    let green = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let hit = |g: &mut Game, id, target, combat, preventable| {
        let source = g.damage_source(id);
        g.apply_damage_batch(&[DamageEvent {
            source,
            target,
            amount: 1,
            combat,
            preventable,
        }]);
        g.advance_replacements(true);
    };
    hit(&mut g, red, Target::Card(green), true, true);
    assert_eq!(g.object_view(green).damage, 0);
    hit(&mut g, red, Target::Player(P), false, true);
    assert_eq!(g.state.players[P.index()].life, 20);
    hit(&mut g, green, Target::Player(Q), true, true);
    assert_eq!(g.state.players[Q.index()].life, 19);
    hit(&mut g, red, Target::Player(P), false, false);
    assert_eq!(g.state.players[P.index()].life, 19);
    g.finish_cleanup();
    hit(&mut g, red, Target::Player(P), true, true);
    assert_eq!(g.state.players[P.index()].life, 18);
}

#[test]
fn strands_flashback_accepts_a_summoning_sick_white_creature_and_exiles_the_spell() {
    let _rules = rules();
    let mut g = scenario(P);
    let card = put(&mut g, P, STRANDS, Zone::Graveyard);
    g.state.players[P.index()].mana = [0; 6];
    let wrong = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut g, Q, "Elite Vanguard", Zone::Battlefield);
    let tapped = put(&mut g, P, "Elite Vanguard", Zone::Battlefield);
    g.state.objects[tapped as usize].tapped = true;
    reject(&mut g, Action::AnnounceFlashback { card });
    let white = put(&mut g, P, "Centaur Safeguard", Zone::Battlefield);
    g.state.objects[white as usize].summoning_sick = true;
    apply_raw_and_index(&mut g, Action::AnnounceFlashback { card });
    pay_flashback(&mut g, &[white]);
    assert!(g.object_view(white).tapped);
    assert!(!g.object_view(wrong).tapped && !g.object_view(foreign).tapped);
    pass_pair(&mut g);
    apply_raw_and_index(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Green,
        },
    );
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    let source = g.damage_source(white);
    g.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(Q),
        amount: 2,
        combat: false,
        preventable: true,
    }]);
    g.advance_replacements(true);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

fn cast_fiend(g: &mut Game, card: CardId) {
    cast(g, card, None);
    pass_pair(g);
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(g, &[Target::Player(Q)]);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn fiend_reveals_the_whole_hand_and_returns_only_the_linked_exile_on_resolution() {
    let _rules = rules();
    let mut g = scenario(P);
    let fiend = put(&mut g, P, FIEND, Zone::Hand);
    let land = put(&mut g, Q, "Island", Zone::Hand);
    let card = put(&mut g, Q, "Shock", Zone::Hand);
    let other = put(&mut g, Q, "Grizzly Bears", Zone::Hand);
    cast_fiend(&mut g, fiend);
    assert!(g.observe(P).known_hand.is_empty());
    pass_pair(&mut g);
    let view = g.observe(P);
    assert!(
        [land, card, other]
            .into_iter()
            .all(|id| view.known_hand.contains(&g.object_ref(id)))
    );
    let choice = view.hand_choice.unwrap();
    assert_eq!(choice.required, 1);
    assert!(!choice.optional);
    assert_eq!(choice.candidates.len(), 2);
    assert!(g.observe(Q).hand_choice.is_none());
    let bad = g.object_ref(land);
    reject(&mut g, Action::ChooseHandCard { object: Some(bad) });
    reject(&mut g, Action::ChooseHandCard { object: None });
    let object = Some(g.object_ref(card));
    apply_raw_and_index(&mut g, Action::ChooseHandCard { object });
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.object_view(other).zone, Zone::Hand);
    g.move_object(fiend, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    let mut changed = g.clone();
    changed.move_object(card, Zone::Graveyard);
    changed.move_object(card, Zone::Exile);
    resolve(&mut changed);
    assert_eq!(changed.object_view(card).zone, Zone::Exile);
    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert_eq!(g.object_view(card).owner, Q);
}

#[test]
fn fiend_leaving_before_entry_resolves_cannot_return_that_exile_even_after_recast() {
    let _rules = rules();
    let mut g = scenario(P);
    let fiend = put(&mut g, P, FIEND, Zone::Hand);
    let bounce = put(&mut g, P, "Unsummon", Zone::Hand);
    let card = put(&mut g, Q, "Shock", Zone::Hand);
    let land = put(&mut g, Q, "Forest", Zone::Hand);
    cast_fiend(&mut g, fiend);
    cast(&mut g, bounce, Some(Target::Card(fiend)));
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    pass_pair(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    pass_pair(&mut g);
    let object = Some(g.object_ref(card));
    apply_raw_and_index(&mut g, Action::ChooseHandCard { object });
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    cast_fiend(&mut g, fiend);
    // Only a land is left, so the new trigger reveals it without a selection.
    resolve(&mut g);
    assert!(g.observe(P).known_hand.contains(&g.object_ref(land)));
    g.move_object(fiend, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
}
