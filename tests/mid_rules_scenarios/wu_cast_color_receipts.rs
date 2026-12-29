use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PERMANENT_COLORS: StatValue = StatValue::Colors(CountFilter::controlled(0));

const WATCH: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may(2),
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Count),
                },
                Instruction::Draw(PlayerSet::Controller, AmountValue::SpellColors),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage {
                amount: AmountValue::Stat(PERMANENT_COLORS),
                mode: DamageMode::Normal,
            }],
        },
    ],
    ..CardRules::EMPTY
};
const PAINT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::SetColors {
            subject: Subject::Targets,
            colors: ColorValue::Fixed(2 | 8 | 16),
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};
fn resolve_top(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn draw_reads_changed_spell_colors_on_the_stack_and_last_known_colors_after_countering() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &WATCH),
        (Card::from_name("Opt").unwrap(), &PAINT),
    ]);
    let who = Player::P0;
    let mut g = scenario(who);
    put(&mut g, who, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, who, "Gold-Forged Thopteryx", Zone::Hand);
    let paint = put(&mut g, who.other(), "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    let mut printed = g.clone();
    resolve_top(&mut printed);
    act(&mut printed, Action::ChooseOptional { accept: true });
    assert_eq!(printed.hand_count(who), 2);
    act(&mut g, Action::Pass);
    cast(&mut g, paint, Some(Target::Spell(spell)));
    resolve_top(&mut g);
    assert_eq!(g.object_view(spell).colors, 2 | 8 | 16);
    assert_eq!(g.spell_characteristics()[0].colors, 2 | 8 | 16);
    let mut live = g.clone();
    resolve_top(&mut live);
    act(&mut live, Action::ChooseOptional { accept: true });
    assert_eq!(live.hand_count(who), 3);
    let id = g.state.stack[0].id;
    assert!(g.counter_stack_item(id, false));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).colors, 1 | 2);
    g.move_object(spell, Zone::Hand);
    resolve_top(&mut g);
    let checkpoint = g.snapshot();
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.hand_count(who), 1);
    let a = Action::ChooseOptional { accept: true };
    let i = g
        .legal_actions()
        .iter()
        .position(|choice| choice == &a)
        .unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(who, indexed.revision(), i).unwrap();
    act(&mut g, a);
    assert_eq!(g.snapshot(), indexed.snapshot());
    act(&mut g, Action::Discard { card: spell });
    assert_eq!(g.hand_count(who), 3);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    g.restore(&checkpoint).unwrap();
    assert_eq!(g.hand_count(who), 1);
}

#[test]
fn choosing_to_discard_for_a_face_down_spell_draws_zero_and_an_adventure_uses_its_own_color() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCH)]);
    let who = Player::P0;
    let mut g = scenario(who);
    put(&mut g, who, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, who, "Dog Walker", Zone::Hand);
    let extra = put(&mut g, who, "Island", Zone::Hand);
    let face_down = announce_hand_disguise(&mut g, spell);
    pay(&mut g);
    assert_eq!(g.object_view(face_down.card).colors, 0);
    resolve_top(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::Discard { card: extra });
    assert_eq!(g.hand_count(who), 0);
    assert_eq!(g.object_view(extra).zone, Zone::Graveyard);

    let mut adventure = scenario(who);
    put(&mut adventure, who, "Hill Giant", Zone::Battlefield);
    let card = put(&mut adventure, who, "Threadbind Clique", Zone::Hand);
    let bear = put(&mut adventure, who.other(), "Bear Cub", Zone::Battlefield);
    adventure.state.objects[bear as usize].tapped = true;
    act(&mut adventure, Action::AnnounceAdventure { card });
    act(
        &mut adventure,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay(&mut adventure);
    resolve_top(&mut adventure);
    act(&mut adventure, Action::ChooseOptional { accept: true });
    assert_eq!(adventure.hand_count(who), 1);
}

#[test]
fn a_disturbed_spell_uses_the_back_face_color_even_after_it_leaves_the_stack() {
    const DISTURB_FRONT: CardRules = CardRules {
        effect: Effect::Creature(1, 3),
        extras: &CardExtras {
            transforming_double_face: true,
            disturb_cost: Some(ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 1,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let front = Card::from_name("Gold-Forged Thopteryx").unwrap();
    let back = Card::from_name("Goblin Piker").unwrap();
    let rules = fixture_rules::activate(&[(Card::HillGiant, &WATCH), (front, &DISTURB_FRONT)]);
    rules.pair_faces(front, back);
    let who = Player::P0;
    let mut g = scenario(who);
    put(&mut g, who, "Hill Giant", Zone::Battlefield);
    let id = spawn(&mut g, who, front, Zone::Graveyard);
    let announce = Action::AnnounceDisturb {
        object: g.object_ref(id),
        flash_surcharge: false,
    };
    act(&mut g, announce);
    pay(&mut g);
    assert_eq!(g.object_view(id).colors, back.colors());
    let spell_id = g.state.stack[0].id;
    assert!(g.counter_stack_item(spell_id, false));
    resolve_top(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.hand_count(who), 1);
}

#[test]
fn death_damage_recounts_granted_colors_on_all_controlled_permanents_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCH)]);
    let who = Player::P0;
    let mut g = scenario(who);
    let source = put(&mut g, who, "Hill Giant", Zone::Battlefield);
    let artifact = put(&mut g, who, "Candy Trail", Zone::Battlefield);
    put(
        &mut g,
        who.other(),
        "Gold-Forged Thopteryx",
        Zone::Battlefield,
    );
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(who.other()),
        },
    );
    let mut no_color = g.clone();
    settle(&mut no_color);
    assert_eq!(no_color.state.players[who.other().index()].life, 20);
    g.set_color_effects(&[artifact], 2 | 8 | 16, AnimationDuration::EndOfTurn);
    settle(&mut g);
    assert_eq!(g.state.players[who.other().index()].life, 17);
}

#[test]
fn color_changes_follow_a_permanent_spell_through_replacement_preview_entry_and_cleanup() {
    const POWER_FROM_COLORS: ScalingModifier = ScalingModifier::source(PERMANENT_COLORS, 1, 0);
    const ENTRANT: CardRules = CardRules {
        effect: Effect::Creature(0, 3),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(POWER_FROM_COLORS)],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(PERMANENT_COLORS),
            )],
        }],
        ..CardRules::EMPTY
    };
    const REPLACEMENT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OtherControlledEntryCountersByManaValue {
                    filter: ReplacementFilter::CreaturePowerAtMost(2),
                    kind: CounterKind::Shield,
                    maximum: 2,
                    at_most: 1,
                    above: 1,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let creature = Card::from_name("Gold-Forged Thopteryx").unwrap();
    let _rules = fixture_rules::activate(&[
        (creature, &ENTRANT),
        (Card::from_name("Candy Trail").unwrap(), &REPLACEMENT),
        (Card::from_name("Opt").unwrap(), &PAINT),
    ]);
    let who = Player::P0;
    let mut g = scenario(who);
    put(&mut g, who, "Candy Trail", Zone::Battlefield);
    let id = spawn(&mut g, who, creature, Zone::Hand);
    let paint = put(&mut g, who.other(), "Opt", Zone::Hand);
    cast(&mut g, id, None);
    let mut printed = g.clone();
    settle(&mut printed);
    assert_eq!(printed.object_view(id).power, 2);
    assert_eq!(printed.counter_count(id, CounterKind::Shield), 1);
    assert_eq!(printed.state.players[who.index()].life, 22);
    act(&mut g, Action::Pass);
    cast(&mut g, paint, Some(Target::Spell(id)));
    resolve_top(&mut g);
    let stack_object = g.object_ref(id);
    let previous = *g
        .state
        .roles
        .as_ref()
        .unwrap()
        .animations
        .iter()
        .find(|row| row.object == stack_object)
        .unwrap();
    let entry = g.entry_move(id, Zone::Battlefield, false);
    let preview = g.ghost_entry_preview(&entry).unwrap();
    assert_eq!((preview.colors, preview.power), (2 | 8 | 16, 3));
    settle(&mut g);
    assert_eq!(g.counter_count(id, CounterKind::Shield), 0);
    assert_eq!(g.state.players[who.index()].life, 23);
    let current = g.object_ref(id);
    assert_ne!(current, stack_object);
    let row = g
        .state
        .roles
        .as_ref()
        .unwrap()
        .animations
        .iter()
        .find(|row| row.object == current)
        .unwrap();
    assert_eq!(
        (row.timestamp, row.expires_turn),
        (previous.timestamp, previous.expires_turn)
    );
    assert_eq!(g.object_view(id).colors, 2 | 8 | 16);
    let mut blinked = g.clone();
    blinked.move_object(id, Zone::Exile);
    blinked.move_object(id, Zone::Battlefield);
    assert_eq!(blinked.object_view(id).colors, creature.colors());
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.object_view(id).colors, creature.colors());
}

#[test]
fn a_recolored_room_keeps_its_door_colors_and_a_copied_cast_trigger_keeps_the_exact_spell() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &WATCH),
        (Card::from_name("Opt").unwrap(), &PAINT),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let camera = put(&mut g, p, "Peter Parker's Camera", Zone::Hand);
    cast(&mut g, camera, None);
    settle(&mut g);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let room = put(&mut g, p, "Dazzling Theater // Prop Room", Zone::Hand);
    let paint = put(&mut g, p.other(), "Opt", Zone::Hand);
    act(
        &mut g,
        Action::AnnounceRoom {
            card: room,
            door: RoomDoor::Left,
            flash_surcharge: false,
        },
    );
    pay(&mut g);
    let trigger = g.state.stack.last().unwrap().id;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: camera,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Film, 1),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Stack(trigger),
        },
    );
    pay(&mut g);
    resolve_top(&mut g);
    assert!(g.state.stack.last().unwrap().is_copy);
    act(&mut g, Action::Pass);
    cast(&mut g, paint, Some(Target::Spell(room)));
    resolve_top(&mut g);
    let mut countered = g.clone();
    let spell = countered.state.stack[0].id;
    assert!(countered.counter_stack_item(spell, false));
    for hand_size in [0, 3] {
        resolve_top(&mut countered);
        assert_eq!(countered.hand_count(p), hand_size);
        act(&mut countered, Action::ChooseOptional { accept: true });
        for _ in 0..hand_size {
            assert_eq!(countered.hand_count(p), hand_size);
            choose(&mut countered, |a| matches!(a, Action::Discard { .. }));
        }
    }
    assert_eq!(countered.hand_count(p), 3);
    assert_eq!(
        countered.state.players[p.index()].cards_discarded_this_turn,
        3
    );
    assert_eq!(countered.state.players[p.index()].cards_drawn_this_turn, 6);
    let captured = g.state.stack.last().unwrap().clone();
    g.state
        .delayed_attack_this_turn
        .get_or_insert_with(Default::default)
        .push(captured);
    for _ in 0..2 {
        resolve_top(&mut g);
        act(&mut g, Action::ChooseOptional { accept: false });
    }
    settle(&mut g);
    assert_eq!(g.object_view(room).zone, Zone::Battlefield);
    assert_eq!(g.object_view(room).colors, 2 | 8 | 16);
    let delayed = &g.state.delayed_attack_this_turn.as_ref().unwrap()[0];
    assert_eq!(delayed.cast_event.as_ref().unwrap().colors, 2 | 8 | 16);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(g.object_view(room).colors, 1);
}
