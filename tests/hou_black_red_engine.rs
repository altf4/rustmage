use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const fn one(rule: TargetRule) -> TargetPlan {
    TargetPlan::Single(TargetSpec::one(rule))
}

const P: Player = Player::P0;
const Q: Player = Player::P1;
const DOOM_KIND: CounterKind = CounterKind::Doom;
const DOOM_CONDITION: TriggerCondition = TriggerCondition::SpellCastMatchingInitialSourceCounters {
    relation: CastRelation::You,
    kind: DOOM_KIND,
};

const MATCHING_CAST: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: DOOM_CONDITION,
        targets: one(TargetRule::Any),
        program: &[
            Instruction::Damage(AmountValue::CastSpellManaValue),
            Instruction::put_counters(Subject::Source, DOOM_KIND, 1),
        ],
    }],
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[(DOOM_KIND, 1)]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const LIVE_UNTAP_LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventKindsUntapInPlayersNextStep {
            players: PlayerSet::Controller,
            kinds: 2,
        }],
    ),
    ..CardRules::EMPTY
};

const TORMENT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::MinusOne, 3),
            Instruction::SacrificeDiscardOrLoseLifeFor {
                player: PlayerSet::TargetController,
                life: 3,
                exclude_target: true,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const GOD_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ExileTargetRevealHandAndExileNameIfSubtype(
            "God",
        )],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn two_committed_spells_at_one_counter_each_keep_their_trigger_through_resolution() {
    let permanent = named("Glorious Anthem");
    let _rules = fixture_rules::activate(&[(permanent, &MATCHING_CAST)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, permanent, Zone::Hand);
    let damage_sink = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, DOOM_KIND), 1);

    for _ in 0..2 {
        let shock = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(damage_sink)));
        choose_target(&mut game, Target::Player(Q));
        assert_eq!(game.counter_count(source, DOOM_KIND), 1);
    }
    assert_eq!(game.state.stack.len(), 4);
    pass_pair(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.counter_count(source, DOOM_KIND), 2);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.counter_count(source, DOOM_KIND), 3);
    assert_eq!(game.object_view(damage_sink).damage, 4);
}

#[test]
fn next_untap_lock_applies_to_lands_that_arrive_or_change_controller_after_resolution() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &LIVE_UNTAP_LOCK)]);
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    let first = put(&mut game, P, "Forest", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Island", Zone::Battlefield);
    let borrowed = put(&mut game, Q, "Mountain", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    for id in [first, theirs, creature] {
        game.state.objects[id as usize].tapped = true;
    }
    cast(&mut game, spell, None);
    settle(&mut game);

    let late = put(&mut game, P, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: late });
    act(&mut game, Action::TapMana { card: late });
    let object = game.object_ref(borrowed);
    game.change_controller(object, P);
    act(&mut game, Action::TapMana { card: borrowed });
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, Q);
    assert!(!game.object_view(theirs).tapped);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(game.state.active, P);
    assert!(!game.object_view(creature).tapped);
    for land in [first, late, borrowed] {
        assert!(game.object_view(land).tapped, "land {land} untapped early");
    }

    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    for land in [first, late, borrowed] {
        assert!(!game.object_view(land).tapped);
    }
}

#[test]
fn torment_uses_current_target_controller_and_cannot_sacrifice_the_exact_target() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &TORMENT)]);
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let anchor = game.object_ref(creature);
    game.change_controller(anchor, Q);
    let public_payment = put(&mut game, Q, "Arcane Signet", Zone::Battlefield);
    let land = put(&mut game, Q, "Island", Zone::Battlefield);
    let private_payment = put(&mut game, Q, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    pass_pair(&mut game);

    assert_eq!(game.actor(), Some(Q));
    assert!(game.observe(P).effect_choice.is_none());
    assert!(game.on_battlefield(creature));
    assert_eq!(game.counter_count(creature, CounterKind::MinusOne), 3);
    reject(&mut game, Action::Sacrifice { object: anchor });
    let land = game.object_ref(land);
    reject(&mut game, Action::Sacrifice { object: land });

    let private_action = Action::Discard {
        card: private_payment,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == private_action)
        .unwrap();
    let revision = game.revision();
    let snapshot = game.snapshot();
    let mut private = game.clone();
    private.apply_index(Q, revision, index).unwrap();
    assert_eq!(private.object_view(private_payment).zone, Zone::Graveyard);
    assert_eq!(private.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(private.state.players[Q.index()].life, 20);
    private.restore(&snapshot).unwrap();
    act(&mut private, private_action);
    assert_eq!(private.object_view(public_payment).zone, Zone::Battlefield);

    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.state.players[Q.index()].life, 17);
    assert_eq!(decline.state.players[P.index()].life, 20);
    let object = game.object_ref(public_payment);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.object_view(public_payment).zone, Zone::Graveyard);
    assert_eq!(game.object_view(private_payment).zone, Zone::Hand);
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn legal_god_uses_its_previous_controller_and_only_exiles_matching_hand_cards() {
    const TEST_GOD: CardRules = CardRules {
        effect: Effect::Creature(6, 6),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &GOD_EXILE),
        (named("Ilharg, the Raze-Boar"), &TEST_GOD),
    ]);
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    let god = put(&mut game, P, "Ilharg, the Raze-Boar", Zone::Battlefield);
    let object = game.object_ref(god);
    game.change_controller(object, Q);
    let names = [(); 2].map(|()| put(&mut game, Q, "Ilharg, the Raze-Boar", Zone::Hand));
    let hidden = put(&mut game, Q, "Forest", Zone::Hand);
    let own = put(&mut game, P, "Ilharg, the Raze-Boar", Zone::Hand);
    let dead = put(&mut game, Q, "Ilharg, the Raze-Boar", Zone::Graveyard);
    let hidden_ref = game.object_ref(hidden);
    assert!(!game.observe(P).known_hand.contains(&hidden_ref));

    cast(&mut game, spell, Some(Target::Card(god)));
    let mut illegal = game.clone();
    illegal.move_object(god, Zone::Graveyard);
    settle(&mut illegal);
    assert!(!illegal.observe(P).known_hand.contains(&hidden_ref));
    assert!(
        names
            .iter()
            .all(|&id| illegal.object_view(id).zone == Zone::Hand)
    );

    settle(&mut game);
    assert_eq!(game.object_view(god).zone, Zone::Exile);
    assert!(
        names
            .iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(game.object_view(own).zone, Zone::Hand);
    assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    assert!(game.observe(P).known_hand.contains(&hidden_ref));
    assert_eq!(game.object_view(hidden).zone, Zone::Hand);

    let mut non_god = scenario(P);
    let spell = put(&mut non_god, P, "Opt", Zone::Hand);
    let target = put(&mut non_god, Q, "Grizzly Bears", Zone::Battlefield);
    let hand = put(&mut non_god, Q, "Grizzly Bears", Zone::Hand);
    let hand_ref = non_god.object_ref(hand);
    cast(&mut non_god, spell, Some(Target::Card(target)));
    settle(&mut non_god);
    assert_eq!(non_god.object_view(target).zone, Zone::Exile);
    assert_eq!(non_god.object_view(hand).zone, Zone::Hand);
    assert!(!non_god.observe(P).known_hand.contains(&hand_ref));
}

const HOUR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::RemoveKeywords(Keywords::INDESTRUCTIBLE),
            },
            Instruction::DamageCreaturesAndPlaneswalkersWithoutSubtype {
                subtype: "Bolas",
                amount: 5,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const SPELL_DAMAGE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSpellDealsDamage,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

const MAW: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::OtherThanSource],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: GroupDamagePlayers::None,
                target_amount: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};

const RED_SPELL_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellCharacteristics {
            colors: 8,
            min_mana: 2,
            max_mana: 2,
        }),
        &[
            Instruction::IfTargetStackSpellHasSubtype {
                kinds: NoncreatureCardType::Instant.spell_mask(),
                subtype: "Adventure",
                skip: 1,
            },
            Instruction::gain_life(1),
            Instruction::Counter,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn hour_hits_creature_and_non_bolas_planeswalker_union_in_one_damage_batch() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &HOUR),
        (named("Glorious Anthem"), &SPELL_DAMAGE),
    ]);
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    let protected_walker = put(&mut game, P, "Nicol Bolas, Dragon-God", Zone::Battlefield);
    let animated_walker = put(&mut game, Q, "Nicol Bolas, Dragon-God", Zone::Battlefield);
    let ordinary_walker = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Battlefield);
    for walker in [protected_walker, animated_walker, ordinary_walker] {
        game.add_counter(walker, CounterKind::Loyalty, 8);
    }
    put(&mut game, P, "Glorious Anthem", Zone::Battlefield);
    let creature = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    let object = game.object_ref(animated_walker);
    game.change_object_form(
        object,
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((6, 6)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    assert_eq!(game.object_view(animated_walker).kinds & 65, 65);
    assert!(game.has_subtype(animated_walker, "Bolas"));

    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(
        game.counter_count(protected_walker, CounterKind::Loyalty),
        8
    );
    assert_eq!(game.counter_count(animated_walker, CounterKind::Loyalty), 3);
    assert_eq!(game.object_view(animated_walker).damage, 5);
    assert_eq!(game.counter_count(ordinary_walker, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[P.index()].life, 21);
}

#[test]
fn other_creature_sweep_spares_current_source_but_not_its_reentered_incarnation() {
    let _rules = fixture_rules::activate(&[(named("Hill Giant"), &MAW)]);
    let mut game = scenario(P);
    let source = put(&mut game, P, "Hill Giant", Zone::Hand);
    let ours = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let theirs = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    let before = game.object_ref(source);

    let mut reentry = game.clone();
    reentry.move_object(source, Zone::Exile);
    reentry.move_object(source, Zone::Battlefield);
    assert_ne!(reentry.object_ref(source), before);
    settle(&mut reentry);
    assert!(reentry.on_battlefield(source));
    assert_eq!(reentry.object_view(source).damage, 3);

    settle(&mut game);
    assert!(game.on_battlefield(source));
    assert_eq!(game.object_view(source).damage, 0);
    assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
}

#[test]
fn copied_adventure_retains_its_stack_color_and_mana_value_when_original_is_countered() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &RED_SPELL_COUNTER)]);
    let mut game = scenario(P);
    let original = put(&mut game, P, "Questing Druid", Zone::Hand);
    let counter_original = put(&mut game, P, "Counterspell", Zone::Hand);
    let counter_copy = put(&mut game, P, "Opt", Zone::Hand);
    let favor = put(&mut game, Q, "Return the Favor", Zone::Hand);
    act(&mut game, Action::AnnounceAdventure { card: original });
    pay(&mut game);

    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    choose_target(&mut game, Target::Spell(original));
    pay(&mut game);
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copied_face = copy.source.unwrap().card;
    assert_eq!(copied_face.name(), "Seek the Beast");
    assert!(copied_face.has_subtype("Adventure"));
    assert_eq!(copy.mana_value(), 2);
    let copy_id = copy.id;

    cast(&mut game, counter_original, Some(Target::Spell(original)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert_eq!(game.object_view(original).card.name(), "Questing Druid");
    assert_eq!(game.state.stack.last().unwrap().id, copy_id);

    act(&mut game, Action::AnnounceCast { card: counter_copy });
    choose_target(&mut game, Target::Stack(copy_id));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(counter_copy).zone, Zone::Graveyard);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.players[P.index()].life, 21);

    let mut ordinary = scenario(P);
    let strike = put(&mut ordinary, P, "Lightning Strike", Zone::Hand);
    let counter = put(&mut ordinary, P, "Opt", Zone::Hand);
    cast(&mut ordinary, strike, Some(Target::Player(Q)));
    cast(&mut ordinary, counter, Some(Target::Spell(strike)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(strike).zone, Zone::Graveyard);
    assert_eq!(ordinary.state.players[P.index()].life, 20);
    assert_eq!(ordinary.state.players[Q.index()].life, 20);
}

#[test]
fn exact_stack_color_checks_do_not_rescan_the_stack_for_each_legal_spell() {
    let count = 64;
    let mut game = scenario(P);
    game.state.players[P.index()].mana[3] = count * 2;
    for _ in 0..count {
        let spell = put(&mut game, P, "Lightning Strike", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(Q)));
    }
    let rule = TargetRule::SpellCharacteristics {
        colors: 8,
        min_mana: 2,
        max_mana: 2,
    };
    Game::limit_next_legality_check(16 * game.state.stack.len());
    let matching = game.check_work(|| {
        game.state
            .stack
            .iter()
            .filter(|spell| game.stack_target_rule_matches(&game, rule, spell, Q))
            .count()
    });
    assert_eq!(matching, Some(count as usize));
}

const DEFEAT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: PLANESWALKER_KIND as u8,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Liliana",
                },
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::LoseLife(PlayerSet::TargetController, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn defeat_uses_the_legal_targets_live_subtype_and_controller_before_destruction() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &DEFEAT)]);
    for (name, indestructible, life, zone) in [
        ("Liliana, Dreadhorde General", false, 17, Zone::Graveyard),
        ("Liliana, Dreadhorde General", true, 17, Zone::Battlefield),
        ("Sorin, Imperious Bloodlord", false, 20, Zone::Graveyard),
    ] {
        let mut game = scenario(P);
        let victim = put(&mut game, P, name, Zone::Battlefield);
        game.add_counter(victim, CounterKind::Loyalty, 5);
        let reference = game.object_ref(victim);
        game.change_controller(reference, Q);
        if indestructible {
            game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        let spell = put(&mut game, P, "Opt", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, zone);
        assert_eq!(game.state.players[P.index()].life, 20);
        assert_eq!(game.state.players[Q.index()].life, life);
    }
}
