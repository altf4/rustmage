//! Shared attachment, modal, and public reveal recipes for Dominaria United.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

const NO_BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
const LEGENDARY_ATTACHMENT: StatValue = StatValue::AttachedPermanentIsLegendary;
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: NO_BONUS,
    }),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: ManaCost {
                    colored: [0; 6],
                    generic: 1,
                },
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentConditionalTrigger {
                    condition: LEGENDARY_ATTACHMENT,
                    ability: 1,
                },
                StaticAbilityFragment::AttachmentConditionalBonus {
                    condition: LEGENDARY_ATTACHMENT,
                    bonus: EquipmentSpec {
                        stats: Stats {
                            power: 1,
                            toughness: 1,
                        },
                        ..NO_BONUS
                    },
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};

const MODAL: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalOnce(&[
            SpellMode {
                text: "Draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            },
            SpellMode {
                text: "Each opponent loses 2 life and you gain 2 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::LoseLife(PlayerSet::Opponent, 2),
                    Instruction::GainLife(PlayerSet::Controller, 2),
                ],
            },
            SpellMode {
                text: "This creature deals 3 damage to up to one other target creature or planeswalker.",
                targets: TargetPlan::Single(TargetSpec {
                    rule: TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 1 | 64,
                        relation: -1,
                        other: true,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    min: 0,
                    max: 1,
                }),
                program: &[Instruction::Damage(3)],
            },
            SpellMode {
                text: "Exile this creature, then return it under an opponent's control.",
                targets: TargetPlan::NONE,
                program: &[Instruction::ExileBattlefieldSourceReturnToOpponent],
            },
        ])],
    }],
    ..CardRules::EMPTY
};

const ARENA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::KickerCount,
                    factor: 3,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureCombatDamagePlayerCohort,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayIfLibraryNotEmpty { skip: 1 },
                Instruction::RevealTopToHandLoseManaValue,
            ],
        },
    ],
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 0,
            },
            ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealTopMoveIfElseMayBottom(
            LibrarySelectionFilter::Kinds(1 | 64),
        )],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn fresh_priority(game: &mut Game) {
    game.give_priority();
    game.prepare_triggers();
}

fn end(game: &mut Game) {
    game.begin_step(Step::End);
    fresh_priority(game);
}

fn combat_hit(game: &Game, source: CardId, target: Target) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat: true,
        preventable: true,
    }
}

fn compare_indexed(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn conditional_attachment_ward_and_stats_follow_the_exact_legendary_recipient() {
    let aura = named("Curious Inquiry");
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    for caster in [Player::P0, Player::P1] {
        let other = caster.other();
        let mut base = scenario(caster);
        let target = put(&mut base, other, "Grizzly Bears", Zone::Battlefield);
        let aura = spawn(&mut base, caster, aura, Zone::Hand);
        cast(&mut base, aura, Some(Target::Card(target)));
        settle(&mut base);
        assert_eq!(stats(&base, target), (2, 2));
        let mut ordinary = base.clone();
        let bounce = put(&mut ordinary, caster, "Unsummon", Zone::Hand);
        cast(&mut ordinary, bounce, Some(Target::Card(target)));
        assert_eq!(ordinary.state.stack.len(), 1);

        base.change_object_form(
            base.object_ref(target),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            AnimationTypeMode::AddLegendary,
        );
        assert_eq!(stats(&base, target), (3, 3));
        let mut ward = base.clone();
        let bounce = put(&mut ward, caster, "Unsummon", Zone::Hand);
        cast(&mut ward, bounce, Some(Target::Card(target)));
        assert_eq!(ward.state.stack.len(), 2);
        let trigger = ward.state.stack.last().unwrap();
        assert_eq!(trigger.controller, other);
        assert_eq!(
            trigger.attachment_trigger.as_ref().unwrap().grantor.card,
            aura
        );
        ward.move_object(aura, Zone::Graveyard);
        pass_pair(&mut ward);
        assert_eq!(
            ward.observe(caster)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            1
        );
        compare_indexed(&mut ward, Action::DeclineResolutionMana);
        assert_eq!(ward.object_view(target).zone, Zone::Battlefield);

        let hit = combat_hit(&base, target, Target::Player(caster));
        base.apply_damage_batch(&[hit]);
        fresh_priority(&mut base);
        settle(&mut base);
        assert_eq!(base.hand_count(other), 1);
        assert_eq!(base.hand_count(caster), 0);
        base.finish_cleanup();
        assert_eq!(stats(&base, target), (2, 2));
    }
}

#[test]
fn modal_end_step_spends_choices_and_a_blink_restarts_the_new_incarnation() {
    let creature = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(creature, &MODAL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, creature, Zone::Battlefield);
    let other = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    end(&mut game);
    compare_indexed(&mut game, Action::ChooseMode { mode: 0 });
    let first = game.state.stack.last().unwrap().id;
    assert!(game.counter_stack_item(first, false));
    end(&mut game);
    reject(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);

    end(&mut game);
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    let mut damaging = game.clone();
    act(
        &mut damaging,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    if damaging.legal_actions().contains(&Action::FinishTargets) {
        act(&mut damaging, Action::FinishTargets);
    }
    settle(&mut damaging);
    assert_eq!(damaging.object_view(other).zone, Zone::Graveyard);
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Battlefield);

    end(&mut game);
    let blink = Action::ChooseMode { mode: 3 };
    compare_indexed(&mut game, blink);
    let reference = game.object_ref(source);
    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Battlefield);
    let replacement = stale.object_ref(source);
    settle(&mut stale);
    assert_eq!(stale.object_ref(source), replacement);
    settle(&mut game);
    assert_ne!(game.object_ref(source), reference);
    assert_eq!(game.object_view(source).controller, player.other());
    game.state.active = player.other();
    end(&mut game);
    for mode in 0..=3 {
        assert!(game.legal_actions().contains(&Action::ChooseMode { mode }));
    }
}

#[test]
fn arena_kickers_and_a_single_blind_choice_per_combat_damage_batch_compose() {
    let enchantment = named("Impact Tremors");
    let _rules = fixture_rules::activate(&[(enchantment, &ARENA)]);
    let player = Player::P0;
    for slots in 0u8..=3 {
        let mut game = scenario(player);
        let arena = spawn(&mut game, player, enchantment, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: arena });
        act(&mut game, Action::ChooseKickerCosts { slots });
        pay(&mut game);
        settle(&mut game);
        let life = 20 + 3 * i128::from(slots.count_ones());
        assert_eq!(game.state.players[player.index()].life, life);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let top = put(&mut game, player, "Hill Giant", Zone::Library);
        let batch = [first, second].map(|id| combat_hit(&game, id, Target::Player(player.other())));
        game.apply_damage_batch(&batch);
        fresh_priority(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        pass_pair(&mut game);
        assert!(game.observe(player.other()).last_library_reveal.is_none());
        assert!(game.observe(player).last_library_reveal.is_none());
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(decline.object_view(top).zone, Zone::Library);
        assert_eq!(decline.state.players[player.index()].life, life);
        assert!(
            decline
                .observe(player.other())
                .last_library_reveal
                .is_none()
        );
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(top).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].life, life - 4);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        let public_reveal = game
            .observe(player.other())
            .last_library_reveal
            .unwrap()
            .revealed;
        assert_eq!(public_reveal.object, RevealedLibraryCard::FACE_ONLY);
        assert_eq!(public_reveal.card, game.object_view(top).card);
    }
}

#[test]
fn filtered_public_top_reveal_moves_matches_or_offers_to_bottom_the_exact_miss() {
    let walker = named("Kaito, Cunning Infiltrator");
    let _rules = fixture_rules::activate(&[(walker, &WALKER)]);
    for player in [Player::P0, Player::P1] {
        for name in ["Grizzly Bears", "Kaito, Cunning Infiltrator", "Island"] {
            let mut game = scenario(player);
            let source = spawn(&mut game, player, walker, Zone::Battlefield);
            game.add_counter(source, CounterKind::Loyalty, 4);
            let next = put(&mut game, player, "Forest", Zone::Library);
            let top = put(&mut game, player, name, Zone::Library);
            act(
                &mut game,
                Action::Activate {
                    card: source,
                    ability: 0,
                    target: None,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                },
            );
            pass_pair(&mut game);
            let player_view = game.observe(player.other());
            let spectator_reveal = player_view.last_library_reveal.as_ref().unwrap().revealed;
            assert_eq!(
                (spectator_reveal.object, spectator_reveal.card),
                (RevealedLibraryCard::FACE_ONLY, named(name))
            );
            assert_eq!(
                game.observe(player)
                    .last_library_reveal
                    .unwrap()
                    .revealed
                    .object
                    .card,
                top
            );
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            if name == "Island" {
                assert!(player_view.library_selection.unwrap().public);
                let choice = game.snapshot();
                reject(&mut game, Action::OrderLibraryBottom { card: next });
                compare_indexed(&mut game, Action::OrderLibraryBottom { card: top });
                assert_eq!(game.state.players[player.index()].library[0], top);
                assert_eq!(game.top_library_card(player), Some(next));
                assert!(game.public_library_top(player).is_none());
                game.restore(&choice).unwrap();
                act(&mut game, Action::FinishLibrarySelection);
                assert_eq!(game.top_library_card(player), Some(top));
                assert_eq!(
                    game.observe(player.other()).known_library_top[player.index()]
                        .map(|revealed| (revealed.object, revealed.card)),
                    Some((RevealedLibraryCard::FACE_ONLY, game.object_view(top).card))
                );
            } else {
                assert_eq!(game.object_view(top).zone, Zone::Hand);
                assert!(player_view.library_selection.is_none());
            }
        }
    }
}

#[test]
fn bottoming_the_only_revealed_card_keeps_its_exact_top_public() {
    let walker = named("Kaito, Cunning Infiltrator");
    let _rules = fixture_rules::activate(&[(walker, &WALKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, walker, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    let library = game.state.players[player.index()].library.clone();
    game.move_objects_raw(&library, Zone::Graveyard);
    let top = put(&mut game, player, "Island", Zone::Library);
    let exact = game.object_ref(top);
    act(
        &mut game,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    pass_pair(&mut game);
    compare_indexed(&mut game, Action::OrderLibraryBottom { card: top });
    assert_eq!(game.top_library_card(player), Some(top));
    assert_eq!(game.object_ref(top), exact);
    assert_eq!(
        game.observe(player).known_library_top[player.index()]
            .unwrap()
            .object,
        exact
    );
    let seen = game.observe(player.other()).known_library_top[player.index()].unwrap();
    assert_eq!(
        (seen.object, seen.card),
        (RevealedLibraryCard::FACE_ONLY, Card::Island)
    );
}
