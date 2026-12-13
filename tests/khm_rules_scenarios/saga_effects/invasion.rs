use super::*;

const GIANT_DISCOUNT: Instruction = Instruction::ReduceNextSubtypeSpellCostThisTurn {
    subtype: "Giant",
    amount: 2,
};
const CHAPTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::MayRevealHandSubtype {
                    subtype: "Giant",
                    skip: 1,
                },
                Instruction::Reflexive { ability: 3 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[GIANT_DISCOUNT],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                object(64),
            ])),
            program: &[Instruction::Damage(2)],
        },
    ],
    ..CardRules::EMPTY
};
const BLINK_WALKER: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(64)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn discounts(g: &Game, p: Player, expected: u64) {
    for viewer in [p, p.other()] {
        let row = &g.observe(viewer).players[p.index()].next_subtype_spell_reductions;
        if expected == 0 {
            assert!(row.is_empty());
        } else {
            assert_eq!(
                row.as_slice(),
                &[NextSubtypeSpellReductionView {
                    subtype: "Giant",
                    generic: expected,
                }]
            );
        }
    }
}

#[test]
fn scry_draw_and_private_giant_reveal_create_a_separate_damage_trigger_only_when_revealed() {
    let saga = Card::from_name("Gadwick's First Duel").unwrap();
    let _scope = fixture_rules::activate(&[
        (saga, &CHAPTERS),
        (Card::GiantGrowth, &ADD_LORE),
        (Card::from_name("Unsummon").unwrap(), &BLINK_WALKER),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let walkers = [p, p.other()].map(|owner| {
        let id = put(&mut g, owner, "Jace, the Perfected Mind", Zone::Battlefield);
        g.add_counter(id, CounterKind::Loyalty, 5);
        id
    });
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Hand);
    let unrelated = put(&mut g, p, "Forest", Zone::Hand);
    let bottom = put(&mut g, p, "Island", Zone::Library);
    let drawn = put(&mut g, p, "Firdoch Core", Zone::Library);
    let source = spawn(&mut g, p, saga, Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    passes(&mut g);
    let seen = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(seen.len(), 2);
    assert!(seen.iter().any(|c| c.id == bottom));
    assert!(seen.iter().any(|c| c.id == drawn));
    assert!(g.observe(p.other()).library_choice.is_none());
    for (card, destination) in [
        (bottom, LibraryDestination::Bottom),
        (drawn, LibraryDestination::Top),
    ] {
        act(&mut g, Action::ArrangeLibrary { card, destination });
    }
    settle(&mut g);
    cast_lore(&mut g, p, source);
    passes(&mut g);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    passes(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert!(g.observe(p).hand_choice.is_some());
    assert!(g.observe(p.other()).hand_choice.is_none());
    let reveal = |g: &Game, id| Action::ChooseHandCard {
        object: Some(g.object_ref(id)),
    };
    let invalid = reveal(&g, unrelated);
    reject(&mut g, invalid);
    let origin = g.snapshot();
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseHandCard { object: None });
    settle(&mut declined);
    assert!(declined.state.stack.is_empty());
    assert!(declined.observe(p.other()).known_hand.is_empty());
    assert_eq!(declined.state.players[p.other().index()].life, 20);
    cast_lore(&mut declined, p, source);
    settle(&mut declined);
    assert_eq!(declined.object_view(source).zone, Zone::Graveyard);
    discounts(&declined, p, 2);

    for (chosen, concealed) in [(drawn, giant), (giant, drawn)] {
        let mut branch = g.clone();
        let reveal = reveal(&branch, chosen);
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| a == &reveal)
            .unwrap();
        branch.apply_index(p, branch.revision(), index).unwrap();
        let mut raw = g.clone();
        act(&mut raw, reveal);
        assert_eq!(branch.snapshot(), raw.snapshot());
        let visible = branch.observe(p.other()).known_hand;
        assert!(visible.contains(&branch.object_ref(chosen)));
        assert!(!visible.contains(&branch.object_ref(concealed)));
        for illegal in [Target::Player(p), Target::Card(bear)] {
            reject(&mut branch, Action::ChooseTarget { target: illegal });
        }
        for id in walkers {
            let mut hit = branch.clone();
            pick_target(&mut hit, Target::Card(id));
            assert_eq!(hit.state.stack.last().unwrap().source.unwrap().id, source);
            assert_eq!(hit.counter_count(id, CounterKind::Loyalty), 5);
            let mut departed = hit.clone();
            let blink = put(&mut departed, p, "Unsummon", Zone::Hand);
            let old = departed.object_ref(id);
            cast(&mut departed, blink, Some(Target::Card(id)));
            passes(&mut departed);
            assert_ne!(departed.object_ref(id), old);
            let returned_loyalty = departed.counter_count(id, CounterKind::Loyalty);
            settle(&mut departed);
            assert_eq!(
                departed.counter_count(id, CounterKind::Loyalty),
                returned_loyalty
            );
            settle(&mut hit);
            assert_eq!(hit.counter_count(id, CounterKind::Loyalty), 3);
        }
        pick_target(&mut branch, Target::Player(p.other()));
        assert_eq!(branch.state.players[p.other().index()].life, 20);
        settle(&mut branch);
        assert_eq!(branch.state.players[p.other().index()].life, 18);
        branch.restore(&origin).unwrap();
        assert!(branch.observe(p.other()).known_hand.is_empty());
    }
}

#[test]
fn next_giant_discount_uses_committed_spell_subtypes_and_the_casting_player_in_every_zone() {
    const DISCOUNT: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[GIANT_DISCOUNT]),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &DISCOUNT),
        (Card::Counterspell, &DUPLICATE_SPELL),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let recipient = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    let registrar = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, registrar, None);
    settle(&mut g);
    let origin = g.snapshot();
    discounts(&g, p, 2);
    discounts(&g, p.other(), 0);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, bear, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
    settle(&mut g);
    discounts(&g, p, 2);

    let opposing_spell = put(&mut g, p.other(), "Nameless Inversion", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, opposing_spell, Some(Target::Card(recipient)));
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
    discounts(&g, p, 2);
    let copy = spawn(&mut g, p, Card::Counterspell, Zone::Hand);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, copy, Some(Target::Spell(opposing_spell)));
    passes(&mut g);
    assert!(g.state.stack.last().unwrap().is_copy);
    discounts(&g, p, 2);
    settle(&mut g);
    discounts(&g, p, 2);

    let hill = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut g, Action::AnnounceCast { card: hill });
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    discounts(&g, p, 2);
    let payment = Action::PayCosts {
        payment: [0, 0, 0, 1, 0, 1],
    };
    let mut replay = g.clone();
    let index = replay
        .legal_actions()
        .iter()
        .position(|a| a == &payment)
        .unwrap();
    replay.apply_index(p, replay.revision(), index).unwrap();
    act(&mut g, payment);
    assert_eq!(g.snapshot(), replay.snapshot());
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
    discounts(&g, p, 0);
    settle(&mut g);
    let second = put(&mut g, p, "Hill Giant", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: second });

    for zone in [Zone::Hand, Zone::Graveyard, Zone::Exile, Zone::Library] {
        g.restore(&origin).unwrap();
        let card = put(&mut g, p, "Nameless Inversion", zone);
        let object = g.object_ref(card);
        let announce = match zone {
            Zone::Hand => Action::AnnounceCast { card },
            Zone::Graveyard => {
                g.grant_graveyard_permission(p, object, GraveyardCastKind::Cast);
                Action::AnnounceCast { card }
            }
            Zone::Exile => {
                g.grant_exile_play_permission(p, object, false);
                Action::AnnounceExile { card }
            }
            Zone::Library => {
                g.state.players[p.index()].library_top_play = true;
                Action::AnnounceCast { card }
            }
            _ => unreachable!(),
        };
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        act(&mut g, announce);
        pick_target(&mut g, Target::Card(recipient));
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, 0],
            },
        );
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.origin, zone);
        assert_eq!(cast.mana_spent(), 1);
        discounts(&g, p, 0);
        settle(&mut g);
        assert_eq!(g.stats(recipient).toughness, 1);
    }

    g.restore(&origin).unwrap();
    let registrar = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, registrar, None);
    settle(&mut g);
    discounts(&g, p, 4);
    let cheap = put(&mut g, p, "Three Tree Mascot", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    cast(&mut g, cheap, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 0);
    discounts(&g, p, 0);
    g.restore(&origin).unwrap();
    let turn = g.state.turn;
    g.state.step = Step::End;
    for _ in 0..12 {
        if g.state.turn != turn {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert!(g.state.turn > turn);
    discounts(&g, p, 0);
}

#[test]
fn live_spell_subtypes_determine_each_reduction_even_on_a_spell_with_no_generic_mana() {
    const TWO_TYPES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                GIANT_DISCOUNT,
                Instruction::ReduceNextSubtypeSpellCostThisTurn {
                    subtype: "Elf",
                    amount: 1,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Divination, &TWO_TYPES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let registrar = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, registrar, None);
    settle(&mut g);
    let leyline = put(&mut g, p, "Leyline of Transformation", Zone::Hand);
    cast(&mut g, leyline, None);
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Giant").unwrap()),
        },
    );
    settle(&mut g);
    let both = g.snapshot();
    assert_eq!(
        g.observe(p).players[p.index()]
            .next_subtype_spell_reductions
            .len(),
        2
    );
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    cast(&mut g, bear, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 1);
    let elf_only = [NextSubtypeSpellReductionView {
        subtype: "Elf",
        generic: 1,
    }];
    assert_eq!(
        g.observe(p).players[p.index()].next_subtype_spell_reductions,
        elf_only
    );
    settle(&mut g);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    cast(&mut g, elf, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 1);
    discounts(&g, p, 0);

    g.restore(&both).unwrap();
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    cast(&mut g, elf, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 1);
    discounts(&g, p, 0);

    g.restore(&both).unwrap();
    let removal = put(&mut g, p, "Disenchant", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(leyline)));
    settle(&mut g);
    assert_eq!(g.object_view(leyline).zone, Zone::Graveyard);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: bear });
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut g, bear, None);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().mana_spent(), 2);
    assert_eq!(
        g.observe(p).players[p.index()]
            .next_subtype_spell_reductions
            .len(),
        2
    );
}
