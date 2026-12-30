//! Resolution cohorts use actual moves, public card colors, and nontargeting choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ELIGIBLE: u16 = CREATURE_KIND | PLANESWALKER_KIND;

const KEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: ELIGIBLE,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::DestroyKindsExceptRemembered(ELIGIBLE),
        ],
    ),
    ..CardRules::EMPTY
};

const EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::permanent(0, TargetRelation::Any),
            min: 0,
            max: 5,
        }),
        &[
            Instruction::ExileTargetsRememberControllers,
            Instruction::CreateTokensForRememberedControllers(Card::DrakeToken),
        ],
    ),
    ..CardRules::EMPTY
};

const STUDIES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(4),
                result: LibraryExile::Remember,
            },
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::DrakeToken,
                amount: AmountValue::MilledCardKinds {
                    any: 2,
                    excluded: 0,
                },
                tapped: false,
            },
            Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::MilledCardsOfColor(ChoiceColor::Blue),
            ),
            Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::MilledCardsOfColor(ChoiceColor::Red),
            ),
        ],
    ),
    ..CardRules::EMPTY
};

const HIT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::AnyNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[],
    }],
    ..CardRules::EMPTY
};

fn drakes(g: &Game, p: Player) -> usize {
    g.state
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card == Card::DrakeToken
        })
        .count()
}

#[test]
fn a_mandatory_nontargeting_union_can_spare_an_opposing_protected_permanent() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &KEEP)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Jace, the Perfected Mind",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 5);
    g.state.objects[enemy as usize].gained_keywords = Keywords::HEXPROOF;
    let rock = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for wrong in [land, rock] {
        let object = g.object_ref(wrong);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    reject(&mut g, Action::ChooseOptional { accept: false });
    for spared in [enemy, walker] {
        let mut branch = g.clone();
        let object = branch.object_ref(spared);
        act(&mut branch, Action::ChooseEffectObject { object });
        settle(&mut branch);
        for id in [own, enemy, walker] {
            assert_eq!(
                branch.object_view(id).zone,
                if id == spared {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(branch.object_view(rock).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(land).zone, Zone::Battlefield);
    }
}

#[test]
fn actual_exiled_targets_including_tokens_reward_their_previous_controllers() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &EXILE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let owned = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let departed = put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    let token = game.create_token_batch_capture(p, Card::DrakeToken, 1, false, None, true)[0].card;
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    for target in [owned, enemy, token, departed] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    game.move_object(departed, Zone::Hand);
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let pass = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        settle(branch);
        assert_eq!(branch.object_view(owned).zone, Zone::Exile);
        assert_eq!(branch.object_view(enemy).zone, Zone::Exile);
        assert_eq!(branch.object_view(departed).zone, Zone::Hand);
        assert_eq!(drakes(branch, p), 2);
        assert_eq!(drakes(branch, p.other()), 1);
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(drakes(&indexed, p), 1);
    assert_eq!(indexed.object_view(owned).zone, Zone::Battlefield);
}

#[test]
fn one_multicolor_exile_counts_for_each_color_and_deals_aggregate_damage() {
    let source = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(Card::Divination, &STUDIES), (source, &HIT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let witness = spawn(&mut g, p, source, Zone::Battlefield);
    let top = ["Mountain", "Galvanic Iteration", "Shock", "Negate"]
        .map(|name| put(&mut g, p, name, Zone::Library));
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(top.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(drakes(&g, p), 1);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let hits = g
        .state
        .stack
        .iter()
        .filter(|packet| packet.source.is_some_and(|source| source.id == witness))
        .collect::<Vec<_>>();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].damage_event.unwrap().amount, 2);
    settle(&mut g);
}

const CLUE: Card = Card::from_catalogue_id(5296);
const SAME_NAME_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::ExileSameNamedCreaturesRememberNontokens,
            Instruction::Investigate {
                players: PlayerSet::TargetController,
                clue: CLUE,
                amount: AmountValue::MovedCount,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn same_name_exile_counts_only_actual_nontoken_departures_for_the_target_controller() {
    struct PreventExile;
    impl Drop for PreventExile {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }

    let _scope = fixture_rules::activate(&[(Card::Divination, &SAME_NAME_EXILE)]);
    let caster = Player::P0;
    let other = caster.other();
    let mut game = scenario(caster);
    let stolen = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), other, None);
    let hexproof = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[hexproof as usize].gained_keywords = Keywords::HEXPROOF;
    let prevented = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let unaffected = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let matching_hand = put(&mut game, other, "Grizzly Bears", Zone::Hand);
    let token = CardId::try_from(game.state.objects.len()).unwrap();
    game.stage_copy_creation(other, CopyRecipe::new(Card::GrizzlyBears), 1);
    assert!(!game.advance_replacements(false));
    assert!(!game.advance_entries());
    let exact_token = game.object_ref(token);
    assert!(game.object_view(token).is_token());

    let spell = spawn(&mut game, caster, Card::Divination, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(token)));
    act(&mut game, Action::Pass);
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    let original_prevented = game.object_ref(prevented);
    let _prevent = PreventExile;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(Some(original_prevented)));
    let pass = game
        .legal_actions()
        .iter()
        .position(|choice| choice == &Action::Pass)
        .unwrap();
    indexed.apply_index(other, game.revision(), pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&game, &indexed] {
        let found = |player| {
            branch
                .controlled_token_ids(player)
                .filter(|&id| branch.object_view(id).card == CLUE)
                .count()
        };
        assert_eq!(found(caster), 0);
        assert_eq!(found(other), 2);
        for id in [stolen, hexproof] {
            assert_eq!(branch.object_view(id).zone, Zone::Exile);
        }
        assert!(!branch.on_battlefield(token) || branch.object_ref(token) != exact_token);
        assert_eq!(branch.object_view(prevented).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(unaffected).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(matching_hand).zone, Zone::Hand);
    }
    indexed.restore(&snapshot).unwrap();
    assert_eq!(indexed.object_ref(token), exact_token);
    assert!(indexed.on_battlefield(token));
}

const BOUNCE_THEN_ZOMBIE_DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::NONLAND_PERMANENT)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Zombie"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::DiscardTargetOwner(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn bounce_follow_up_discards_from_owner_and_rechecks_the_casters_zombie() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &BOUNCE_THEN_ZOMBIE_DISCARD)]);
    let caster = Player::P0;
    let owner = caster.other();
    let mut game = scenario(caster);
    let target = put(&mut game, owner, "Shambling Ghast", Zone::Battlefield);
    let own_hand = put(&mut game, caster, "Forest", Zone::Hand);
    let owner_hand = put(&mut game, owner, "Island", Zone::Hand);
    let target_ref = game.object_ref(target);
    game.change_controller(target_ref, caster);
    assert_eq!(game.object_view(target).controller, caster);
    let spell = spawn(&mut game, caster, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut no_other_zombie = game.clone();
    settle(&mut no_other_zombie);
    assert_eq!(no_other_zombie.object_view(target).zone, Zone::Hand);
    assert_eq!(no_other_zombie.object_view(owner_hand).zone, Zone::Hand);

    put(&mut game, caster, "Festering Mummy", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(target).zone, Zone::Hand);
    assert_eq!(game.actor(), Some(owner));
    assert_eq!(
        game.state.pending,
        Pending::EffectDiscard {
            player: owner,
            remaining: 1
        }
    );
    let menu = game.legal_actions();
    assert!(menu.contains(&Action::Discard { card: target }));
    assert!(!menu.contains(&Action::Discard { card: own_hand }));
    assert!(
        !game
            .observe(caster)
            .objects
            .iter()
            .any(|object| object.id == owner_hand)
    );
    let choice = Action::Discard { card: owner_hand };
    let index = menu.iter().position(|action| action == &choice).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(owner, game.revision(), index).unwrap();
    act(&mut game, choice);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(owner_hand).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own_hand).zone, Zone::Hand);
}

const SEARCH_AFTER_COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::spell(SORCERY_KIND))),
        &[Instruction::CounterSpellThenSearchItsControllerIfGraveyardTypes(4)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn counter_search_checks_graveyard_after_countering_and_does_not_refill_hand() {
    let negate = Card::from_name("Negate").unwrap();
    let _scope = fixture_rules::activate(&[(negate, &SEARCH_AFTER_COUNTER)]);
    let caster = Player::P0;
    let controller = caster.other();
    let mut game = scenario(caster);
    let [_, _, artifact] = ["Forest", "Grizzly Bears", "Short Bow"]
        .map(|name| put(&mut game, caster, name, Zone::Graveyard));
    let stolen = put(&mut game, caster, "Divination", Zone::Hand);
    let matching = ["Divination"; 3].map(|name| put(&mut game, controller, name, Zone::Hand));
    game.move_object(matching[1], Zone::Graveyard);
    game.move_object(matching[2], Zone::Library);
    let others = put(&mut game, controller, "Island", Zone::Hand);
    let own_namesake = put(&mut game, caster, "Divination", Zone::Library);
    let response = spawn(&mut game, caster, negate, Zone::Hand);

    cast(&mut game, stolen, None);
    let stack_object = game.object_ref(stolen);
    game.change_controller(stack_object, controller);
    cast(&mut game, response, Some(Target::Spell(stolen)));

    let mut below_threshold = game.clone();
    below_threshold.move_object(artifact, Zone::Exile);
    settle(&mut below_threshold);
    assert_eq!(below_threshold.object_view(stolen).zone, Zone::Graveyard);
    assert_eq!(below_threshold.object_view(matching[0]).zone, Zone::Hand);

    let mut uncounterable = game.clone();
    put(&mut uncounterable, caster, "Opt", Zone::Graveyard);
    let original = uncounterable.state.stack[0].id;
    uncounterable.mark_spell_uncounterable(original);
    act(&mut uncounterable, Action::Pass);
    act(&mut uncounterable, Action::Pass);
    assert_eq!(uncounterable.object_view(stolen).zone, Zone::Stack);
    assert!(uncounterable.observe(caster).effect_choice.is_some());
    act(&mut uncounterable, Action::FinishSearch);
    assert_eq!(uncounterable.object_view(matching[0]).zone, Zone::Hand);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(stolen).zone, Zone::Graveyard);
    assert!(game.observe(controller).effect_choice.is_none());
    assert!(game.observe(caster).effect_choice.is_some());
    for id in [others, own_namesake, stolen] {
        let object = game.object_ref(id);
        reject(&mut game, Action::SelectResolutionExile { object });
    }
    for id in matching {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    assert_eq!(
        game.observe(controller).players[controller.index()].cards_drawn_this_turn,
        0
    );
    assert!(
        matching
            .into_iter()
            .all(|id| game.object_view(id).zone == Zone::Exile)
    );
}

const REVEALED_HAND_NAME_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[
            Instruction::RevealTargetHandExileNonlandRemember,
            Instruction::If {
                guard: StepGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
                skip: 1,
            },
            Instruction::SearchTargetPlayerForRememberedExileName,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn remembered_hand_exile_searches_structured_split_names_without_refilling() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &REVEALED_HAND_NAME_SEARCH)]);
    let caster = Player::P0;
    let opponent = caster.other();
    let mut game = scenario(caster);
    for name in ["Forest", "Grizzly Bears", "Short Bow", "Opt"] {
        put(&mut game, caster, name, Zone::Graveyard);
    }
    let split = "Discovery // Dispersal";
    let choice = put(&mut game, opponent, split, Zone::Hand);
    let alternate = put(&mut game, opponent, split, Zone::Hand);
    let hidden = put(&mut game, opponent, split, Zone::Library);
    let land = put(&mut game, opponent, "Island", Zone::Hand);
    let spell = spawn(&mut game, caster, Card::Divination, Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = game.object_ref(land);
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    let object = game.object_ref(choice);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    assert_eq!(game.object_view(choice).zone, Zone::Exile);
    assert!(game.observe(opponent).effect_choice.is_none());
    assert!(game.observe(caster).effect_choice.is_some());
    for id in [alternate, hidden] {
        let object = game.object_ref(id);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    assert_eq!(
        game.observe(opponent).players[opponent.index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(game.object_view(alternate).zone, Zone::Exile);
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
}
