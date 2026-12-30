use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const MANA: ManaCost = ManaCost {
    colored: [0, 0, 1, 0, 0, 0],
    generic: 0,
};
const BLITZ_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::HASTE).when(StatValue::SourceBlitzed),
        ),
        StaticAbilityFragment::SourceConditionalDeathTrigger {
            condition: StatValue::SourceBlitzed,
            ability: 0,
        },
    ],
}];
pub(super) const BLITZ: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    static_groups: BLITZ_GROUPS,
    extras: &CardExtras {
        blitz: Some(&BlitzSpec::fixed(MANA)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BLITZ_FROM_GRAVEYARD: CardRules = CardRules {
    extras: &CardExtras {
        blitz: Some(&BlitzSpec {
            life: 2,
            from_graveyard: true,
            ..BlitzSpec::fixed(MANA)
        }),
        ..CardExtras::EMPTY
    },
    ..BLITZ
};
const COUNTER_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Ability {
            controller: CastRelation::Any,
            triggered_only: true,
        })),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const COLLECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayCollectedExileOnceEachTurn],
    }],
    ..CardRules::EMPTY
};
const ONE_PLAY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                result: LibraryExile::Remember,
            },
            Instruction::GrantRememberedExilePlayAllowanceUntilNextEndStep,
        ],
    }],
    ..CardRules::EMPTY
};

const THREE_COLORS: ColorCount = ColorCount::Exactly(3);
const COLOR_FILTERED_PLAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                result: LibraryExile::Remember,
            },
            Instruction::GrantExiled(ExileGrant {
                access: ExileAccess::CastMatching(ExileCastColor::SpellColorCount(THREE_COLORS)),
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
            Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(MANA.colored),
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellColorCount(THREE_COLORS),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            }),
        ],
    ),
    ..CardRules::EMPTY
};
const COLOR_FILTERED_BLITZ: CardRules = CardRules {
    extras: &CardExtras {
        blitz: Some(&BlitzSpec {
            mana: ManaCost { generic: 1, ..MANA },
            life: 2,
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    ..BLITZ
};

fn blitz(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::AnnounceBlitz { object });
    pay(game);
}

fn advance_to_end_step_trigger(game: &mut Game) -> u64 {
    for _ in 0..36 {
        if let Some(item) = game.state.stack.last()
            && item.kind == StackKind::DelayedSacrifice
        {
            assert_eq!(game.state.step, Step::End);
            return item.id;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("no Blitz sacrifice trigger at {:?}", game.state.step);
}

fn choose_cost(game: &mut Game, wanted: CastCostClause) {
    let transaction = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let index = transaction
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == wanted)
        .expect("requested unpaid cost clause");
    act(
        game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
}

fn finish_exile_blitz_costs(game: &mut Game) {
    act(game, Action::BeginOrderedCosts);
    choose_cost(game, CastCostClause::Life(2));
    choose_cost(game, CastCostClause::Mana);
    pay(game);
}

#[test]
fn graveyard_blitz() {
    let p = Player::P0;
    for source in ["", "The Holodeck", "Muldrotha, the Gravetide"] {
        let mut g = scenario(p);
        let zone = if source.is_empty() {
            Zone::Hand
        } else {
            put(&mut g, p, source, Zone::Battlefield);
            Zone::Graveyard
        };
        let id = put(&mut g, p, "Girder Goons", zone);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 3];
        let before = g.snapshot();
        let actions = g.legal_actions();
        let index = actions
            .iter()
            .position(|a| {
                matches!(a,
            Action::AnnounceBlitz { object } | Action::AnnounceBlitzWithOrigin {object,..}
                if object.card == id)
            })
            .unwrap_or_else(|| panic!("missing Blitz for {source}"));
        let mut branch = g.clone();
        branch.apply_index(p, branch.revision(), index).unwrap();
        act(&mut g, actions[index].clone());
        assert_eq!(branch.snapshot(), g.snapshot());
        pay(&mut g);
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Blitz
        );
        settle(&mut g);
        assert!(g.keywords(id).contains(Keywords::HASTE));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let second = put(&mut g, p, "Girder Goons", Zone::Graveyard);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 3];
        assert!(!g.legal_actions().iter().any(
            |a| matches!(a,Action::AnnounceBlitzWithOrigin {object,..} if object.card==second)
        ));
        branch.restore(&before).unwrap();
        assert_eq!(branch.legal_actions(), actions);
    }
}

#[test]
fn noctis_keeps_both_graveyard_and_blitz_life_payments() {
    let p = Player::P0;
    for (name, mana, life) in [
        ("Girder Goons", [0, 0, 1, 0, 0, 3], 3),
        ("Tenacious Underdog", [0, 0, 2, 0, 0, 2], 5),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, "Noctis, Prince of Lucis", Zone::Battlefield);
        put(&mut g, p, "Encroaching Mycosynth", Zone::Battlefield);
        let card = put(&mut g, p, name, Zone::Graveyard);
        let action = Action::AnnounceBlitzWithOrigin {
            object: g.object_ref(card),
            origin: PaidCastOrigin::GraveyardLife {
                life: 3,
                entry_counter: Some(CounterKind::Finality),
            },
            flash_surcharge: false,
        };
        g.state.players[p.index()].mana = mana;
        g.state.players[p.index()].life = life - 1;
        reject(&mut g, action.clone());
        g.state.players[p.index()].life = 20;
        act(&mut g, action);
        act(&mut g, Action::BeginOrderedCosts);
        choose_cost(&mut g, CastCostClause::Life(3));
        if life == 5 {
            choose_cost(&mut g, CastCostClause::Life(2));
        }
        choose_cost(&mut g, CastCostClause::Mana);
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].life, 20 - life);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::Finality), 1);
        assert!(g.keywords(card).contains(Keywords::HASTE));
    }
}

#[test]
fn osteomancer_payable_blitz() {
    let p = Player::P0;
    for mana in [[0, 0, 1, 0, 0, 4], [0, 0, 1, 0, 0, 3]] {
        let mut g = scenario(p);
        let adept = put(&mut g, p, "Osteomancer Adept", Zone::Battlefield);
        choose(
            &mut g,
            |a| matches!(a, Action::Activate { card, .. } if *card == adept),
        );
        settle(&mut g);
        let food = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
        let card = put(&mut g, p, "Girder Goons", Zone::Graveyard);
        g.state.players[p.index()].mana = mana;
        let action = Action::AnnounceGraveyardPaid {
            object: g.object_ref(card),
            permission: g.observe(p).paid_graveyard_cast_permissions[0].id,
            face: CastFace::Normal,
            method: CastMethod::Blitz,
            flash_surcharge: false,
        };
        let mut no_food = g.clone();
        no_food.move_object(food, Zone::Exile);
        reject(&mut no_food, action.clone());
        act(&mut g, action);
        pay(&mut g);
        choose_cost(&mut g, CastCostClause::OriginForage);
        act(
            &mut g,
            Action::ChooseForageRoute {
                route: ForageRoute::Food,
            },
        );
        let object = g.object_ref(food);
        act(&mut g, Action::ChooseForage { object });
        settle(&mut g);
        assert_eq!(g.object_view(food).zone, Zone::Graveyard);
        assert_eq!(g.counter_count(card, CounterKind::Finality), 1);
        assert!(g.keywords(card).contains(Keywords::HASTE));
        assert_eq!(g.state.players[p.index()].mana[5], mana[5] - 3);
    }
}

#[test]
fn holodeck_outside_blitz() {
    let p = Player::P0;
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
            seed: 20261023,
            starting_player: p,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![Card::from_name("Girder Goons").unwrap()], vec![]],
        },
    )
    .unwrap();
    let mut g = scenario(p);
    g.state.outside_game = configured.state.outside_game;
    put(&mut g, p, "The Holodeck", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 3];
    choose(&mut g, |a| {
        matches!(a, Action::SelectOutsideSourcePlay { .. })
    });
    choose(&mut g, |a| {
        matches!(a, Action::AnnounceBlitzWithOrigin { .. })
    });
    pay(&mut g);
    let card = g.state.stack.last().unwrap().source.unwrap().id;
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    assert!(g.keywords(card).contains(Keywords::HASTE));
    assert_eq!(g.observe(p).source_play_uses.len(), 1);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn lightstall_tax_applies_to_blitz() {
    let p = Player::P0;
    let mut offered = Vec::new();
    for generic in [3, 4, 5] {
        let name = "Girder Goons";
        let mut g = scenario(p.other());
        let inquisitor = put(&mut g, p.other(), "Lightstall Inquisitor", Zone::Hand);
        let id = put(&mut g, p, name, Zone::Hand);
        put(&mut g, p, "Bear Cub", Zone::Hand);
        cast(&mut g, inquisitor, None);
        for _ in 0..4 {
            act(&mut g, Action::Pass);
        }
        let object = g.object_ref(id);
        act(&mut g, Action::SelectResolutionExile { object });
        for _ in 0..80 {
            if g.state.active == p && g.state.step == Step::Main1 {
                break;
            }
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::PutTrigger { .. }
                )
            });
        }
        assert_eq!(g.actor(), Some(p));
        assert_eq!(g.state.step, Step::Main1);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        g.state.players[0].mana = [0, 0, 1, 0, 0, generic];
        let actions = g.legal_actions();
        offered.push(
            actions
                .iter()
                .filter(|a| !matches!(a, Action::Concede | Action::Pass | Action::PlayLand { .. }))
                .count(),
        );
        if generic >= 4 {
            choose(&mut g, |a| {
                matches!(a, Action::AnnounceBlitzWithOrigin {
                object, origin: PaidCastOrigin::TaxedExile { .. }, ..
            } if object.card == id)
            });
            pay(&mut g);
            settle(&mut g);
            assert!(g.keywords(id).contains(Keywords::HASTE));
            assert_eq!(g.state.players[p.index()].mana[5], generic - 4);
        }
    }
    assert_eq!(offered, [0, 1, 2]);
}

#[test]
fn blitz_from_the_library_top_keeps_its_life_and_counter_costs() {
    const TOP_PERMISSION: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::LookAtLibraryTop,
                StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter,
            ],
        }],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider, &TOP_PERMISSION),
        (Card::GrizzlyBears, &BLITZ_FROM_GRAVEYARD),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, provider, Zone::Battlefield);
    let donor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let top = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
    let permission = LibraryTopCastPermission {
        source: game.object_ref(source),
        definition: provider,
        ability: 0,
        copy_origin: None,
    };
    let object = game.object_ref(top);
    let blitz = Action::AnnounceLibraryTop {
        object,
        face: CastFace::Normal,
        method: CastMethod::Blitz,
        flash_surcharge: false,
        permission,
    };
    game.state.players[player.index()].mana = MANA.colored;
    game.set_counters(foreign, Counters::of(CounterKind::Shield, 1));
    reject(&mut game, blitz.clone());
    game.set_counters(donor, Counters::of(CounterKind::Shield, 1));
    game.state.players[player.index()].life = 1;
    reject(&mut game, blitz.clone());
    game.state.players[player.index()].life = 20;
    reject(&mut game, Action::AnnounceBlitz { object });
    assert!(game.observe(player.other()).known_library_top[player.index()].is_none());
    act(&mut game, blitz);
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::OriginCounters(1));
    let object = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object,
            counter: CounterKind::Shield,
        },
    );
    choose_cost(&mut game, CastCostClause::Life(2));
    choose_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert_eq!(game.counter_count(donor, CounterKind::Shield), 0);
    assert_eq!(game.counter_count(foreign, CounterKind::Shield), 1);
    settle(&mut game);
    assert!(game.keywords(top).contains(Keywords::HASTE));
    advance_to_end_step_trigger(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn both_ordinary_exile_grants_can_pay_blitz_using_the_chosen_exact_permission() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLITZ_FROM_GRAVEYARD),
        (Card::HillGiant, &COLLECTION),
        (Card::LlanowarElves, &ONE_PLAY),
    ]);
    for (player, collection) in [(Player::P0, true), (Player::P1, false)] {
        let mut game = scenario(player);
        let owner = if collection { player.other() } else { player };
        let creature = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Library);
        let selected = if collection {
            let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
            game.exile_each_top_with_collection_counter(player);
            Action::AnnounceLinkedAlternative {
                object: game.object_ref(creature),
                source: game.object_ref(provider),
                method: CastMethod::Blitz,
            }
        } else {
            let source = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
            game.move_object(source, Zone::Graveyard);
            game.prepare_triggers();
            settle(&mut game);
            Action::AnnounceExileAllowanceBlitz {
                object: game.object_ref(creature),
                allowance: game.observe(player).paid_exile_allowances[0].id,
            }
        };
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
        let ordinary = Action::AnnounceBlitz {
            object: game.object_ref(creature),
        };
        reject(&mut game, ordinary.clone());
        let actual_mana = if collection {
            [0, 0, 0, 1, 0, 0]
        } else {
            MANA.colored
        };
        game.state.players[player.index()].mana = [0; 6];
        reject(&mut game, selected.clone());
        game.state.players[player.index()].mana = actual_mana;
        game.state.players[player.index()].life = 1;
        reject(&mut game, selected.clone());
        game.state.players[player.index()].life = STARTING_LIFE;

        let mut independent = game.clone();
        independent.grant_exile_play_permission(player, game.object_ref(creature), false);
        independent.state.players[player.index()].mana = MANA.colored;
        act(&mut independent, ordinary);
        finish_exile_blitz_costs(&mut independent);
        let independently_paid = independent.observe(player);
        assert!(independently_paid.source_play_uses.is_empty());
        assert_eq!(
            independently_paid.paid_exile_allowances.len(),
            usize::from(!collection)
        );

        let mut aborted = game.clone();
        let linker = put(&mut aborted, player, "Banishing Light", Zone::Battlefield);
        let returned = put(&mut aborted, player.other(), "Bear Cub", Zone::Exile);
        aborted.state.exile_links.push(ExileLink {
            source: aborted.object_ref(linker),
            exiled: aborted.object_ref(returned),
            return_zone: Zone::Battlefield,
            ability_origin: None,
        });
        act(&mut aborted, selected.clone());
        assert!(aborted.state.cast_rollback.is_some());
        aborted.finish_cast_rollback(false);
        assert_eq!(aborted.object_view(creature).zone, Zone::Exile);
        assert!(aborted.legal_actions().contains(&selected));

        act(&mut game, selected);
        assert!(game.observe(player).source_play_uses.is_empty());
        assert_eq!(
            game.observe(player).paid_exile_allowances.len(),
            usize::from(!collection)
        );
        finish_exile_blitz_costs(&mut game);
        let packet = game.state.stack.last().unwrap();
        let cast = packet.cast.unwrap();
        assert_eq!((cast.origin, cast.method), (Zone::Exile, CastMethod::Blitz));
        assert_eq!(cast.payment, actual_mana);
        assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
        assert_eq!(
            game.observe(player).source_play_uses.len(),
            usize::from(collection)
        );
        assert!(game.observe(player).paid_exile_allowances.is_empty());
        settle(&mut game);
        assert!(game.keywords(creature).contains(Keywords::HASTE));
        advance_to_end_step_trigger(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn color_filtered_exile_permission_admits_blitz_and_its_restricted_mana() {
    let three_colors = Card::from_name("Soul of Windgrace").unwrap();
    let offer = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[
        (three_colors, &COLOR_FILTERED_BLITZ),
        (Card::GrizzlyBears, &COLOR_FILTERED_BLITZ),
        (offer, &COLOR_FILTERED_PLAY),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let eligible = spawn(&mut game, player, three_colors, Zone::Library);
    let excluded = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
    let unrelated = spawn(&mut game, player, three_colors, Zone::Exile);
    let source = spawn(&mut game, player, offer, Zone::Hand);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 2];
    cast(&mut game, source, None);
    settle(&mut game);

    let spell = Action::AnnounceBlitz {
        object: game.object_ref(eligible),
    };
    assert_eq!(game.object_view(eligible).zone, Zone::Exile);
    assert_eq!(game.object_view(excluded).zone, Zone::Exile);
    reject(&mut game, spell.clone());
    game.state.players[player.index()].mana[5] = 1;
    let mut unrestricted = game.clone();
    unrestricted.state.players[player.index()].mana[2] += 1;
    for card in [excluded, unrelated] {
        let object = game.object_ref(card);
        reject(&mut unrestricted, Action::AnnounceBlitz { object });
    }
    unrestricted.move_object(eligible, Zone::Graveyard);
    unrestricted.move_object(eligible, Zone::Exile);
    let reincarnated = unrestricted.object_ref(eligible);
    reject(
        &mut unrestricted,
        Action::AnnounceBlitz {
            object: reincarnated,
        },
    );
    let before = game.snapshot();
    assert_eq!(
        game.apply(player.other(), spell.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(game.snapshot(), before);

    let mut no_life = game.clone();
    no_life.state.players[player.index()].life = 1;
    reject(&mut no_life, spell.clone());

    let mut expired = game.clone();
    for _ in 0..2 {
        expired.state.step = Step::End;
        act(&mut expired, Action::Pass);
        act(&mut expired, Action::Pass);
    }
    assert_eq!(expired.state.active, player);
    expired.begin_step(Step::Main1);
    expired.state.players[player.index()].mana = [0, 0, 1, 0, 0, 1];
    assert_eq!(expired.object_view(eligible).zone, Zone::Exile);
    reject(&mut expired, spell.clone());

    let mut aborted = game.clone();
    let linker = put(&mut aborted, player, "Banishing Light", Zone::Battlefield);
    let returned = put(&mut aborted, player.other(), "Bear Cub", Zone::Exile);
    aborted.state.exile_links.push(ExileLink {
        source: aborted.object_ref(linker),
        exiled: aborted.object_ref(returned),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    let checkpoint = aborted.snapshot();
    act(&mut aborted, spell.clone());
    act(&mut aborted, Action::BeginOrderedCosts);
    choose_cost(&mut aborted, CastCostClause::Life(2));
    aborted.finish_cast_rollback(false);
    assert_eq!(aborted.snapshot(), checkpoint);
    assert!(aborted.legal_actions().contains(&spell));

    act(&mut game, spell);
    finish_exile_blitz_costs(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!((cast.origin, cast.method), (Zone::Exile, CastMethod::Blitz));
    assert_eq!(cast.payment, [0, 0, 1, 0, 0, 1]);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    settle(&mut game);
    assert!(game.keywords(eligible).contains(Keywords::HASTE));
}

#[test]
fn blitz_uses_alternative_mana_and_draws_after_an_independent_end_step_sacrifice() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLITZ)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    let grave_copy = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let grave_object = game.object_ref(grave_copy);
    reject(
        &mut game,
        Action::AnnounceBlitz {
            object: grave_object,
        },
    );

    let mut normal = game.clone();
    cast(&mut normal, creature, None);
    settle(&mut normal);
    assert!(!normal.keywords(creature).contains(Keywords::HASTE));
    assert!(normal.observe(player).delayed_sacrifices.is_empty());

    game.state.players[player.index()].mana = MANA.colored;
    blitz(&mut game, creature);
    let stack = game.state.stack.last().unwrap();
    assert_eq!(stack.cast.unwrap().method, CastMethod::Blitz);
    assert_eq!(stack.cast.unwrap().payment, MANA.colored);
    assert_eq!(stack.mana_value(), 2);
    settle(&mut game);
    let entrant = game.object_ref(creature);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    assert_eq!(game.observe(player).delayed_sacrifices[0].tokens, [entrant]);

    advance_to_end_step_trigger(&mut game);
    assert_eq!(game.object_ref(creature), entrant);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn blitz_graveyard_origin_and_life_payment_are_owned_by_the_cast_transaction() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLITZ_FROM_GRAVEYARD)]);
    let player = Player::P1;
    let mut parent = scenario(player);
    let creature = spawn(&mut parent, player, Card::GrizzlyBears, Zone::Graveyard);
    let object = parent.object_ref(creature);
    let announce = Action::AnnounceBlitz { object };
    parent.state.players[player.index()].life = 1;
    parent.state.players[player.index()].mana = MANA.colored;
    reject(&mut parent, announce.clone());

    parent.state.players[player.index()].life = 3;
    act(&mut parent, announce);
    act(&mut parent, Action::BeginOrderedCosts);
    let payment = parent
        .legal_actions()
        .iter()
        .enumerate()
        .find_map(|(index, action)| {
            let Action::ChooseCastCost { clause } = action else {
                return None;
            };
            let transaction = parent.state.announcing.as_ref()?.cast_costs.as_ref()?;
            (transaction.clauses[usize::from(*clause)].clause == CastCostClause::Life(2))
                .then(|| (index, action.clone()))
        })
        .expect("ordered life cost is legal");
    assert!(parent.observe(player.other()).cast_costs.is_none());
    let revision = parent.revision();
    let snapshot = parent.snapshot();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    assert_eq!(
        raw.apply(player.other(), payment.1.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), snapshot);
    act(&mut raw, payment.1.clone());
    indexed.apply_index(player, revision, payment.0).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());

    for child in [&mut raw, &mut indexed] {
        choose_cost(child, CastCostClause::Mana);
        pay(child);
        let cast = child.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.method, CastMethod::Blitz);
        assert_eq!(cast.origin, Zone::Graveyard);
        assert_eq!(child.state.players[player.index()].life, 1);
        settle(child);
        assert!(child.keywords(creature).contains(Keywords::HASTE));
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let mut restored = scenario(player);
    restored.restore(&snapshot).unwrap();
    act(&mut restored, payment.1);
    choose_cost(&mut restored, CastCostClause::Mana);
    pay(&mut restored);
    settle(&mut restored);
    assert_eq!(raw.snapshot(), restored.snapshot());
}

#[test]
fn countered_blitz_spell_never_schedules_and_countered_sacrifice_keeps_the_death_ability() {
    let counter_ability = Card::from_name("Think Twice").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BLITZ),
        (counter_ability, &COUNTER_ABILITY),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
    let stifle = spawn(&mut game, opponent, counter_ability, Zone::Hand);
    let murder = put(&mut game, opponent, "Murder", Zone::Hand);
    blitz(&mut game, creature);

    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    cast(&mut countered, cancel, Some(Target::Spell(creature)));
    settle(&mut countered);
    assert_eq!(countered.object_view(creature).zone, Zone::Graveyard);
    assert!(countered.observe(player).delayed_sacrifices.is_empty());
    assert_eq!(
        countered.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    settle(&mut game);
    let delayed = advance_to_end_step_trigger(&mut game);
    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    game.state.players[opponent.index()].mana = [8; 6];
    cast(&mut game, stifle, Some(Target::Stack(delayed)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    cast(&mut game, murder, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn blitz_abilities_survive_restoring_the_original_text_but_are_not_acquired_by_copying() {
    let other = Card::from_name("Bear Cub").unwrap();
    let original = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(original, &BLITZ), (other, &BLITZ_FROM_GRAVEYARD)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = spawn(&mut game, player, original, Zone::Hand);
    let anchor = put(&mut game, player, "Forest", Zone::Battlefield);
    blitz(&mut game, creature);
    settle(&mut game);
    let entrant = game.object_ref(creature);
    let anchor_ref = game.object_ref(anchor);
    assert!(game.keywords(creature).contains(Keywords::HASTE));

    for definition in [Card::from_name("Llanowar Elves").unwrap(), other, original] {
        let mut copied = game.clone();
        copied.apply_temporary_copy(
            entrant,
            CopyRecipe::new(definition),
            CopyDeadline::WhileSource { source: anchor_ref },
        );
        assert_eq!(copied.object_view(creature).card, definition);
        assert!(!copied.keywords(creature).contains(Keywords::HASTE));
        advance_to_end_step_trigger(&mut copied);
        settle(&mut copied);
        assert_eq!(copied.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(
            copied.state.players[player.index()].cards_drawn_this_turn,
            0
        );
    }

    game.apply_temporary_copy(
        entrant,
        CopyRecipe::new(other),
        CopyDeadline::WhileSource { source: anchor_ref },
    );
    game.move_object(anchor, Zone::Graveyard);
    assert_eq!(game.object_ref(creature), entrant);
    assert_eq!(game.object_view(creature).card, original);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    advance_to_end_step_trigger(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn a_normal_graveyard_permission_allows_blitz_without_the_cards_own_permission() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLITZ)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let object = game.object_ref(creature);
    let blitz_action = Action::AnnounceBlitz { object };
    reject(&mut game, blitz_action.clone());

    let mut limited = game.clone();
    limited.grant_graveyard_permission(player, object, GraveyardCastKind::Flashback);
    reject(&mut limited, blitz_action.clone());

    game.grant_graveyard_permission(player, object, GraveyardCastKind::Cast);
    game.state.players[player.index()].mana = MANA.colored;
    act(&mut game, blitz_action);
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::Blitz);
    assert_eq!(cast.origin, Zone::Graveyard);
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
}
