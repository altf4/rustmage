use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const BAG: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileGraveyardArrival {
            from: TriggerObject::Event,
            result: ArrivalExile::Link,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::ReturnLinkedExileToHand],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

const FILTERED_SACRIFICES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::Sacrifice,
                        any: &[CostMatch::ColorCount(ColorCount::Exactly(0))],
                    },
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::gain_life(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::SacrificePermanents(2),
                        any: &[CostMatch::Subtype("Scion")],
                    },
                    filter: SacrificeFilter {
                        subtype: Some("Eldrazi"),
                        ..SacrificeFilter::ANY
                    },
                }),
                ..ActivationCost::ZERO
            },
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};

#[test]
fn filtered_sacrifices_require_live_color_and_the_full_subtype_intersection() {
    let body = Card::from_name("Ornithopter").unwrap();
    let _rules = fixture_rules::activate(&[(body, &FILTERED_SACRIFICES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, body, Zone::Battlefield);
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let alien = put(&mut game, player, "Eldrazi Devastator", Zone::Battlefield);
    let scion = spawn(
        &mut game,
        player,
        Card::from_catalogue_id(15990),
        Zone::Battlefield,
    );
    reject(&mut game, activate(source, 1));
    let changeling = put(&mut game, player, "Littjara Kinseekers", Zone::Battlefield);
    for (mode, chosen, invalid) in [
        (0, &[alien][..], &[source, colored][..]),
        (1, &[scion, changeling][..], &[alien, colored][..]),
    ] {
        let mut branch = game.clone();
        act(&mut branch, activate(source, mode));
        if branch.legal_actions().contains(&Action::BeginOrderedCosts) {
            act(&mut branch, Action::BeginOrderedCosts);
        }
        if matches!(branch.state.pending, Pending::CastCosts { .. }) {
            choose(&mut branch, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            });
        }
        for &id in invalid {
            let object = branch.object_ref(id);
            reject(&mut branch, Action::ChooseAdditionalCost { object });
        }
        for &id in chosen {
            let object = branch.object_ref(id);
            let choice = Action::ChooseAdditionalCost { object };
            let mut indexed = branch.clone();
            apply_indexed(&mut indexed, &choice);
            act(&mut branch, choice);
            assert_eq!(branch.snapshot(), indexed.snapshot());
        }
        if branch
            .legal_actions()
            .contains(&Action::FinishAdditionalCostGroup)
        {
            act(&mut branch, Action::FinishAdditionalCostGroup);
        }
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        settle(&mut branch);
        assert_eq!(
            branch.state.players[player.index()].life,
            21 + i128::from(mode)
        );
        for &id in chosen {
            assert!(!branch.on_battlefield(id));
        }
    }
}

fn apply_indexed(game: &mut Game, action: &Action) {
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == action)
        .unwrap();
    game.apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn competing_discard_triggers_link_to_one_incarnation_and_its_paid_return_survives_reentry() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &BAG)]);
    for p in [Player::P0, Player::P1] {
        let mut root = scenario(p);
        let a = put(&mut root, p, "Short Bow", Zone::Battlefield);
        let b = put(&mut root, p, "Short Bow", Zone::Battlefield);
        let discard = put(&mut root, p, "Opt", Zone::Hand);
        root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 8];
        root.discard_batch(&[discard], None);
        root.prepare_triggers();
        let saved = root.snapshot();
        for (first_to_stack, winner) in [(a, b), (b, a)] {
            let mut game = root.clone();
            let first = game
                .state
                .ordering_triggers
                .iter()
                .find(|t| t.source.is_some_and(|s| s.id == first_to_stack))
                .unwrap()
                .id;
            let action = Action::PutTrigger { id: first };
            let mut replay = game.clone();
            apply_indexed(&mut replay, &action);
            act(&mut game, action);
            assert_eq!(game.snapshot(), replay.snapshot());
            while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
            }
            settle(&mut game);
            let linked = game.observe(p.other()).linked_exile;
            assert_eq!(linked.len(), 1);
            assert_eq!(linked[0].source, game.object_ref(winner));
            assert_eq!(linked[0].exiled, game.object_ref(discard));
            act(&mut game, activate(first_to_stack, 0));
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Exile);
            let incarnation = game.object_ref(winner);
            act(&mut game, activate(winner, 0));
            pay(&mut game);
            assert_eq!(game.object_view(winner).zone, Zone::Graveyard);
            assert_eq!(game.state.players[p.index()].mana, [0; 6]);
            game.move_object(winner, Zone::Battlefield);
            assert_ne!(game.object_ref(winner), incarnation);
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Hand);
            replay.restore(&saved).unwrap();
            assert_eq!(replay.snapshot(), root.snapshot());
        }
    }
}

const TEMPLE: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::UnlessRevealOrControlSubtype("Dragon"),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::ChosenColor(1))],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RETURNING_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
        ..ABILITY
    }],
    ..CardRules::EMPTY
};

fn mana(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn entry_color(color: ChoiceColor) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(color),
    }
}

#[test]
fn the_reveal_is_optional_even_with_a_dragon_and_the_chosen_color_lasts_for_one_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Hidden Cataract").unwrap(), &TEMPLE)]);
    let p = Player::P1;
    for (board, hand, reveal, tapped) in [
        (false, false, false, true),
        (false, true, false, true),
        (false, true, true, false),
        (true, true, false, false),
        (true, true, true, false),
    ] {
        let mut game = scenario(p);
        if board {
            put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
        }
        put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
        let dragon = hand.then(|| put(&mut game, p, "Shivan Dragon", Zone::Hand));
        let land = put(&mut game, p, "Hidden Cataract", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let chosen = dragon.map(|id| game.object_ref(id)).filter(|_| reveal);
        act(&mut game, Action::ChooseEntryBehold { object: chosen });
        for color in ChoiceColor::ALL {
            assert!(game.legal_actions().contains(&entry_color(color)));
        }
        act(&mut game, entry_color(ChoiceColor::Blue));
        assert_eq!(game.object_view(land).tapped, tapped);
        if let Some(id) = dragon {
            assert_eq!(
                game.observe(p.other())
                    .known_hand
                    .contains(&game.object_ref(id)),
                reveal
            );
        }
        if tapped {
            reject(&mut game, mana(land, BLUE));
            game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        }
        reject(&mut game, mana(land, [1, 0, 0, 0, 0, 0]));
        act(&mut game, mana(land, BLUE));
        let original = game.object_ref(land);
        game.move_object(land, Zone::Exile);
        let movement = game.entry_move(land, Zone::Battlefield, true);
        game.stage_entries(vec![movement], None);
        assert!(game.advance_entries());
        act(&mut game, Action::ChooseEntryBehold { object: None });
        act(&mut game, entry_color(ChoiceColor::Green));
        assert_ne!(game.object_ref(land), original);
        assert!(game.object_view(land).tapped);
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        reject(&mut game, mana(land, BLUE));
        act(&mut game, mana(land, [0, 0, 0, 0, 1, 0]));
    }
}

const DUNGEON: CardRules = CardRules {
    effect: Effect::Dungeon,
    extras: &CardExtras {
        dungeon_rooms: &[DungeonRoom {
            name: "Entrance",
            exits: &[],
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DungeonRoom,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
const MANA_ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
    ..ABILITY
};
const ANIMATE: ActivatedAbility = ActivatedAbility {
    program: &[Instruction::ChangeForm {
        subject: Subject::Source,
        mode: AnimationTypeMode::AddCreature,
        spec: &AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Named(&["Goblin"]),
            base: Some((3, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        colors: Some(8),
        base_size: None,
    }],
    ..ABILITY
};
const DESCENT: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        MANA_ABILITY,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 4,
                mana_component: true,
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::TapPermanents(1),
                        any: &[CostMatch::Legendary],
                    },
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::VentureIntoDungeon(&[Card::Island])],
            sorcery: true,
            ..ABILITY
        },
        ANIMATE,
    ],
    ..CardRules::EMPTY
};
const HELPER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[MANA_ABILITY],
    ..CardRules::EMPTY
};

#[test]
fn a_sorcery_activation_reserves_the_source_tap_and_a_distinct_live_legend_before_venture() {
    let _rules = fixture_rules::activate(&[
        (Card::Island, &DUNGEON),
        (Card::from_name("Boseiju, Who Endures").unwrap(), &DESCENT),
        (Card::from_name("Fynn, the Fangbearer").unwrap(), &HELPER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let land = put(&mut game, p, "Boseiju, Who Endures", Zone::Battlefield);
        let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(
            &mut game,
            p.other(),
            "Fynn, the Fangbearer",
            Zone::Battlefield,
        );
        choose(
            &mut game,
            |a| matches!(a, Action::Activate { card, ability: 2, .. } if *card == land),
        );
        settle(&mut game);
        assert!(game.object_view(land).is_creature() && game.object_view(land).is_legendary());
        let start = activate(land, 1);
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
        reject(&mut game, start.clone());
        let helper = put(&mut game, p, "Fynn, the Fangbearer", Zone::Battlefield);
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut game, start.clone());
        game.state.players[p.index()].mana[5] = 4;
        game.state.objects[helper as usize].tapped = true;
        reject(&mut game, start.clone());
        game.state.objects[helper as usize].tapped = false;
        game.state.objects[helper as usize].summoning_sick = true;
        game.state.step = Step::End;
        reject(&mut game, start.clone());
        game.state.step = Step::Main1;
        act(&mut game, start);
        if game.legal_actions().contains(&Action::BeginOrderedCosts) {
            act(&mut game, Action::BeginOrderedCosts);
        }
        if matches!(game.state.pending, Pending::CastCosts { .. }) {
            let clause = game
                .observe(p)
                .cast_costs
                .unwrap()
                .clauses
                .iter()
                .position(|c| c.clause == CastCostClause::Additional)
                .unwrap() as u16;
            act(&mut game, Action::ChooseCastCost { clause });
        }
        for invalid in [land, foreign, other] {
            let object = game.object_ref(invalid);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let choice = Action::ChooseAdditionalCost {
            object: game.object_ref(helper),
        };
        let saved = game.snapshot();
        let mut indexed = game.clone();
        apply_indexed(&mut indexed, &choice);
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        while game.state.announcing.is_some() {
            if game
                .legal_actions()
                .contains(&Action::FinishAdditionalCostGroup)
            {
                act(&mut game, Action::FinishAdditionalCostGroup);
            } else if matches!(game.state.pending, Pending::CastCosts { .. }) {
                choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }));
            } else {
                pay(&mut game);
            }
        }
        assert!(game.object_view(land).tapped && game.object_view(helper).tapped);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        game.move_object(land, Zone::Exile);
        game.move_object(helper, Zone::Exile);
        pass_pair(&mut game);
        if game.legal_actions().contains(&Action::ChooseDungeon {
            dungeon: Card::Island,
        }) {
            act(
                &mut game,
                Action::ChooseDungeon {
                    dungeon: Card::Island,
                },
            );
        }
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 22);
        indexed.restore(&saved).unwrap();
        assert!(!indexed.object_view(land).tapped && !indexed.object_view(helper).tapped);
        assert_eq!(indexed.state.players[p.index()].mana[5], 4);
    }
}

const DEN: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            ANIMATE.program[0],
            Instruction::GrantSourceTriggerUntilEndOfTurn(0),
        ],
        ..ABILITY
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5324),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn each_attack_grant_creates_a_tapped_goblin_with_an_independent_defender_and_no_declaration() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Hidden Cataract").unwrap(), &DEN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Hidden Cataract", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    for _ in 0..2 {
        act(&mut game, activate(land, 0));
        pay(&mut game);
        settle(&mut game);
    }
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: land });
    act(&mut game, Action::FinishAttackers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(game.state.stack.len(), 2);
    let defenders = [
        CombatDefender::Planeswalker(game.object_ref(walker)),
        CombatDefender::Player(p.other()),
    ];
    for defender in defenders {
        pass_pair(&mut game);
        act(&mut game, Action::ChooseMobilizeDefender { defender });
    }
    let mut tokens = game.state.attackers.iter().filter(|a| a.card != land);
    for defender in defenders {
        let attacker = tokens.next().expect("one token from each grant");
        assert_eq!(attacker.defender, Some(defender));
        assert!(game.object_view(attacker.card).tapped);
        assert!(game.has_subtype(attacker.card, "Goblin"));
        assert_eq!(stats(&game, attacker.card), (1, 1));
        assert_eq!(game.object_view(attacker.card).colors, 8);
    }
    assert!(tokens.next().is_none());
    assert_eq!(game.declared_attackers_this_turn(p), 1);
    assert!(game.state.stack.is_empty());
}

#[test]
fn the_chosen_returned_land_and_color_determine_whether_opt_can_be_cast() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Hidden Cataract").unwrap(), &TEMPLE),
        (Card::from_name("Short Bow").unwrap(), &RETURNING_SOURCE),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Short Bow", Zone::Battlefield);
        let land = put(&mut game, p, "Hidden Cataract", Zone::Exile);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        game.state.exile_links.push(ExileLink {
            ability_origin: None,
            source: game.object_ref(source),
            exiled: game.object_ref(land),
            return_zone: Zone::Battlefield,
        });
        game.state.players[p.index()].mana = [0; 6];
        reject(&mut game, Action::AnnounceCast { card: spell });
        let dragon = put(&mut game, p, "Shivan Dragon", Zone::Hand);
        let object = game.object_ref(dragon);
        reject(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, mana(source, COLORLESS));
        assert_eq!(game.state.pending, Pending::EntryBehold { player: p });
        assert!(!game.observe(p.other()).known_hand.contains(&object));
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseEntryBehold { object: None });
        act(&mut decline, entry_color(ChoiceColor::Blue));
        assert!(decline.object_view(land).tapped);
        reject(&mut decline, Action::AnnounceCast { card: spell });
        let choice = Action::ChooseEntryBehold {
            object: Some(object),
        };
        let saved = game.snapshot();
        let mut indexed = game.clone();
        apply_indexed(&mut indexed, &choice);
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.observe(p.other()).known_hand.contains(&object));
        for color in ChoiceColor::ALL {
            if color != ChoiceColor::Blue {
                let mut wrong = game.clone();
                act(&mut wrong, entry_color(color));
                reject(&mut wrong, Action::AnnounceCast { card: spell });
            }
        }
        act(&mut game, entry_color(ChoiceColor::Blue));
        assert!(!game.object_view(land).tapped);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, mana(land, BLUE));
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, COLORLESS);
        assert_eq!(game.object_view(spell).zone, Zone::Stack);
        indexed.restore(&saved).unwrap();
        assert!(!indexed.observe(p.other()).known_hand.contains(&object));
        assert_eq!(indexed.state.pending, Pending::EntryBehold { player: p });
    }
}
