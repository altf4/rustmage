//! Fixed printed alternatives are choices. Equal payments from other routes stay distinguishable.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const TWO_BLUE: ManaCost = ManaCost {
    colored: [0, 2, 0, 0, 0, 0],
    generic: 0,
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfPrintedManaAlternative {
                cost: TWO_BLUE,
                paid: true,
                skip: 1,
            },
            Instruction::gain_life(3),
            Instruction::IfPrintedManaAlternative {
                cost: TWO_BLUE,
                paid: false,
                skip: 1,
            },
            Instruction::gain_life(1),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(TWO_BLUE)],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellAlternativeManaCost(TWO_BLUE)],
    }],
    ..CardRules::EMPTY
};
const FREE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileTopCastFree {
            amount: AmountValue::Fixed(1),
            kinds: 12,
        }],
    ),
    ..CardRules::EMPTY
};

fn printed(game: &Game, spell: CardId, origin: PaidCastOrigin) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(spell),
        face: CastFace::Normal,
        cost: TWO_BLUE,
        flash_surcharge: false,
        origin,
    }
}

#[test]
fn three_equal_payments_distinguish_the_normal_external_and_printed_routes() {
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SPELL), (Card::HillGiant, &PROVIDER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, card, Zone::Hand);
    let provider = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    game.state.players[p.index()].mana = TWO_BLUE.colored;
    let saved = game.snapshot();
    let dedicated = printed(&game, spell, PaidCastOrigin::Ordinary);
    let external = Action::AnnounceCastWithManaAlternative {
        object: game.object_ref(spell),
        provider: game.object_ref(provider),
        cost: TWO_BLUE,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    for (action, choose_x, selected, reward) in [
        (Action::AnnounceCast { card: spell }, true, None, 1),
        (external, false, None, 1),
        (dedicated, false, Some(TWO_BLUE), 3),
    ] {
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|legal| legal == &action)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if choose_x {
            act(&mut game, Action::ChooseX { value: 0 });
        } else {
            reject(&mut game, Action::ChooseX { value: 1 });
        }
        pay(&mut game);
        let item = game.state.stack.last().unwrap();
        assert_eq!(item.x, Some(0));
        let cast = item.cast.unwrap();
        assert_eq!(cast.payment, TWO_BLUE.colored);
        assert_eq!(cast.printed_mana_alternative, selected);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 20 + reward);
        game.restore(&saved).unwrap();
        assert_eq!(game.object_view(spell).zone, Zone::Hand);
    }
}

#[test]
fn an_exile_tax_changes_the_invoice_and_a_copy_keeps_the_chosen_base_without_paying() {
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SPELL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, card, Zone::Exile);
    let teacher = put(&mut game, p, "Teach by Example", Zone::Hand);
    put(&mut game, p.other(), "Aven Interrupter", Zone::Battlefield);
    cast(&mut game, teacher, None);
    settle(&mut game);
    let action = printed(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, action.clone());
    game.grant_exile_play_permission(p, game.object_ref(spell), false);
    game.state.players[p.index()].mana = TWO_BLUE.colored;
    reject(&mut game, action.clone());
    let taxed = [0, 2, 0, 0, 0, 2];
    game.state.players[p.index()].mana = taxed;
    act(&mut game, action);
    reject(
        &mut game,
        Action::PayCosts {
            payment: TWO_BLUE.colored,
        },
    );
    act(&mut game, Action::PayCosts { payment: taxed });
    assert_eq!(game.state.stack[0].cast.unwrap().payment, taxed);
    for _ in 0..12 {
        if game.state.stack.last().is_some_and(|item| item.is_copy) {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::Pass)
        });
    }
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.x, Some(0));
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    assert_eq!(copy.cast.unwrap().printed_mana_alternative, Some(TWO_BLUE));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 26);
}

#[test]
fn casting_without_paying_its_mana_cost_cannot_also_pay_the_printed_alternative() {
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let offer = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(card, &SPELL), (offer, &FREE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, card, Zone::Library);
    let offer = spawn(&mut game, p, offer, Zone::Hand);
    cast(&mut game, offer, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player: p });
    let illegal = printed(&game, spell, PaidCastOrigin::PaidResolution);
    reject(&mut game, illegal);
    let object = game.object_ref(spell);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.x, Some(0));
    assert_eq!(item.cast.unwrap().printed_mana_alternative, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
}

const ONE_WHITE: ManaCost = ManaCost {
    colored: [1, 0, 0, 0, 0, 0],
    generic: 0,
};
const GROUP_ALTERNATIVE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaAndTapPermanents {
            mana: ONE_WHITE,
            count: 4,
            filter: SacrificeFilter {
                keywords: Keywords::FLYING,
                ..SacrificeFilter::CREATURE
            },
        }],
    }],
    ..CardRules::EMPTY
};
const GRANTED_WHITE_ALTERNATIVE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellAlternativeManaCost(ONE_WHITE)],
    }],
    ..CardRules::EMPTY
};

fn ordered_clause(game: &mut Game, clause: CastCostClause) {
    let player = game.actor().unwrap();
    let index = game
        .observe(player)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap();
    act(
        game,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

#[test]
fn a_printed_mana_and_tap_alternative_reserves_only_its_eligible_group() {
    let creature = Card::from_name("Serra Angel").unwrap();
    let artifact = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (creature, &GROUP_ALTERNATIVE),
        (artifact, &GRANTED_WHITE_ALTERNATIVE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.state.players[player.index()].mana = ONE_WHITE.colored;
        let spell = spawn(&mut game, player, creature, Zone::Hand);
        let natural = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let gained = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.state.objects[gained as usize].gained_keywords = Keywords::FLYING;
        game.state.objects[gained as usize].summoning_sick = true;
        let third = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let tapped = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        game.state.objects[tapped as usize].tapped = true;
        let enemy = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
        let noncreature = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        game.state.objects[noncreature as usize].gained_keywords = Keywords::FLYING;

        let dedicated = Action::AnnouncePrintedManaAlternative {
            object: game.object_ref(spell),
            face: CastFace::Normal,
            cost: ONE_WHITE,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        };
        let normal = Action::AnnounceCast { card: spell };
        reject(&mut game, dedicated.clone());
        reject(&mut game, normal.clone());

        let mut full = game.clone();
        full.state.players[player.index()].mana = [2, 0, 0, 0, 0, 3];
        act(&mut full, normal);
        pay(&mut full);
        assert!(
            full.state
                .stack
                .last()
                .unwrap()
                .cast
                .unwrap()
                .printed_mana_alternative
                .is_none()
        );
        assert!(!full.object_view(natural).tapped);

        let mut granted = game.clone();
        let provider = spawn(&mut granted, player, artifact, Zone::Battlefield);
        let external = Action::AnnounceCastWithManaAlternative {
            object: granted.object_ref(spell),
            provider: granted.object_ref(provider),
            face: CastFace::Normal,
            cost: ONE_WHITE,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        };
        act(&mut granted, external);
        pay(&mut granted);
        assert!(!granted.object_view(gained).tapped);

        let fourth = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[fourth as usize].gained_keywords = Keywords::FLYING;
        game.increase_spell_generic_cost_this_turn(player, 1);
        // The fourth flyer is also the only available mana producer.
        reject(&mut game, dedicated.clone());
        game.state.players[player.index()].mana[5] = 1;
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|row| *row == dedicated)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, dedicated.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.restore(&checkpoint).unwrap();
        act(&mut game, dedicated);
        assert_eq!(game.snapshot(), indexed.snapshot());

        act(&mut game, Action::BeginOrderedCosts);
        ordered_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        ordered_clause(&mut game, CastCostClause::Additional);
        for id in [tapped, enemy, noncreature] {
            let object = game.object_ref(id);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let object = game.object_ref(natural);
        let first = Action::ChooseAdditionalCost { object };
        act(&mut game, first.clone());
        reject(&mut game, first);
        for id in [gained, third, fourth] {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseAdditionalCost { object });
        }

        for id in [natural, gained, third, fourth] {
            assert!(game.object_view(id).tapped);
        }
        for id in [enemy, noncreature] {
            assert!(!game.object_view(id).tapped);
        }
        let cast = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.printed_mana_alternative, Some(ONE_WHITE));
        assert_eq!(cast.payment, [1, 0, 0, 0, 0, 1]);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn alternative_materials_still_require_the_guard_and_cost_modifiers() {
    const MATERIAL: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SelfAlternativeWithPayment {
                mana: ManaCost::ZERO,
                guard: &StepGuard::ControlsPermanentSubtypeAny(&["Swamp"]),
                payment: &AdditionalCost {
                    kind: EffectChoiceKind::PayLife(4),
                    filter: SacrificeFilter::ANY,
                },
            }],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &MATERIAL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let card = put(&mut game, player, "Opt", Zone::Hand);
        let action = Action::AnnouncePrintedManaAlternative {
            object: game.object_ref(card),
            face: CastFace::Normal,
            cost: ManaCost::ZERO,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        };
        put(&mut game, player.other(), "Swamp", Zone::Battlefield);
        reject(&mut game, action.clone());
        let swamp = put(&mut game, player, "Swamp", Zone::Battlefield);
        game.state.objects[swamp as usize].tapped = true;
        game.state.players[player.index()].life = 3;
        reject(&mut game, action.clone());
        game.state.players[player.index()].life = 5;
        assert!(game.legal_actions().contains(&action));
        game.increase_spell_generic_cost_this_turn(player, 1);
        reject(&mut game, action.clone());
        game.state.players[player.index()].mana[5] = 1;
        let before = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|row| row == &action)
            .unwrap();
        let mut other = game.clone();
        other.apply_index(player, other.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), other.snapshot());
        game.restore(&before).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), other.snapshot());
        act(&mut game, Action::BeginOrderedCosts);
        ordered_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        ordered_clause(&mut game, CastCostClause::Additional);
        act(&mut game, Action::ChooseAdditionalLife);
        assert_eq!(game.state.players[player.index()].life, 1);
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
    }
}

const EMERGE_PRICE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 2,
};
const EMERGE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Emerge(EMERGE_PRICE)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_donor_reduces_the_alternative_generic_cost_and_preserves_its_color() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMERGE_CREATURE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let spell = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    let action = |game: &Game, donor| Action::AnnounceEmerge {
        object: game.object_ref(spell),
        face: CastFace::Normal,
        sacrifice: game.object_ref(donor),
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    put(&mut game, player, "Island", Zone::Battlefield);
    let invalid = action(&game, enemy);
    reject(&mut game, invalid);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let action = action(&game, donor);
    let donor = game.object_ref(donor);
    let view = game.observe(player);
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, view.revision, index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    game.restore(&checkpoint).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let revision = game.revision();
    let attempt = game.observe(player).attempt.unwrap().attempt_id;
    let automatic = game
        .auto_pay_mana(player, revision, attempt, &Default::default())
        .unwrap();
    assert_eq!(automatic.payment, Some([0, 1, 0, 0, 0, 0]));
    for action in automatic.actions {
        act(&mut indexed, action);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
    for branch in [&mut game, &mut indexed] {
        if branch.state.announcing.is_some() {
            ordered_clause(branch, CastCostClause::OriginSacrificeCreature(Some(donor)));
        }
        assert_eq!(branch.state.stack.last().unwrap().mana_value(), 4);
        assert_eq!(branch.object_view(donor.card).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(enemy).zone, Zone::Battlefield);
        settle(branch);
        assert_eq!(branch.object_view(spell).zone, Zone::Battlefield);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn sacrifice_observer_checks_the_ordinary_mana_window_of_a_spell_with_emerge() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfSacrificedDuringEmergeCast,
            &[Instruction::gain_life(3)],
        )],
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Grizzly Bears").unwrap();
    let _rules =
        fixture_rules::activate(&[(watcher, &WATCHER), (Card::HillGiant, &EMERGE_CREATURE)]);
    let player = Player::P0;
    for during_cast in [false, true] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 3];
        let altar = put(&mut game, player, "Ashnod's Altar", Zone::Battlefield);
        let donor = spawn(&mut game, player, watcher, Zone::Battlefield);
        let spell = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        let activate = Action::AnnounceMana {
            card: altar,
            ability: 0,
            production: [0, 0, 0, 0, 0, 2],
            counter_payment: Counters::default(),
        };
        let life = game.state.players[player.index()].life;
        if during_cast {
            act(&mut game, Action::AnnounceCast { card: spell });
        }
        act(&mut game, activate);
        let saved_donor = game.object_ref(donor);
        act(
            &mut game,
            Action::ChooseAdditionalCost {
                object: saved_donor,
            },
        );
        if game.state.announcing.as_ref().is_some_and(|announcement| {
            announcement
                .item
                .source
                .is_some_and(|source| source.id == altar)
        }) {
            pay(&mut game);
        }
        assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, life);
        if !during_cast {
            act(&mut game, Action::AnnounceCast { card: spell });
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            life + if during_cast { 3 } else { 0 }
        );
    }

    let mut game = scenario(player);
    game.state.players[player.index()].mana = EMERGE_PRICE.colored;
    let donor = spawn(&mut game, player, watcher, Zone::Battlefield);
    let donor = game.object_ref(donor);
    let spell = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
    let object = game.object_ref(spell);
    let life = game.state.players[player.index()].life;
    act(
        &mut game,
        Action::AnnounceEmerge {
            object,
            face: CastFace::Normal,
            sacrifice: donor,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    ordered_clause(&mut game, CastCostClause::Mana);
    pay(&mut game);
    ordered_clause(
        &mut game,
        CastCostClause::OriginSacrificeCreature(Some(donor)),
    );
    assert_eq!(game.object_view(donor.card).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, life);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life + 3);
}

#[test]
fn emerge_admits_an_exact_raw_donor_beyond_the_indexed_prefix() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMERGE_CREATURE)]);
    let player = Player::P0;
    for count in [16, 17, 45] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = EMERGE_PRICE.colored;
        let spell = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        for _ in 0..(2 * count) {
            put(
                &mut game,
                player.other(),
                "Grizzly Bears",
                Zone::Battlefield,
            );
        }
        let donors: Vec<_> = (0..count)
            .map(|_| put(&mut game, player, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let view = game.observe(player);
        assert_eq!(
            view.actions
                .iter()
                .filter(|a| matches!(a, Action::AnnounceEmerge { .. }))
                .count(),
            16
        );
        let last = game.object_ref(*donors.last().unwrap());
        let action = |sacrifice| Action::AnnounceEmerge {
            object: game.object_ref(spell),
            sacrifice,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        };
        let stale = action(ObjectRef {
            generation: last.generation + 1,
            ..last
        });
        let legal = action(last);
        assert_eq!(view.actions.contains(&legal), count == 16);
        reject(&mut game, stale);
        act(&mut game, legal);
        act(&mut game, Action::BeginOrderedCosts);
        ordered_clause(&mut game, CastCostClause::Mana);
        pay(&mut game);
        ordered_clause(
            &mut game,
            CastCostClause::OriginSacrificeCreature(Some(last)),
        );
        assert_eq!(game.object_view(last.card).zone, Zone::Graveyard);
    }
}

const CREATURE_TAX: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControllerCreatureSpellTax(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_creature_spell_tax_can_apply_only_to_its_sources_controller() {
    let provider = Card::from_name("Walking Ballista").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &CREATURE_TAX)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        let spell = spawn(&mut game, caster, Card::HillGiant, Zone::Hand);
        spawn(&mut game, Player::P0, provider, Zone::Battlefield);
        game.state.players[caster.index()].mana = [0, 0, 0, 1, 0, 3];
        let action = Action::AnnounceCast { card: spell };
        if caster == Player::P0 {
            reject(&mut game, action.clone());
            game.state.players[caster.index()].mana[5] += 1;
        }
        assert!(game.legal_actions().contains(&action));
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn a_controller_creature_tax_cohort_is_priced_once_for_a_wide_action_menu() {
    let provider = Card::from_name("Walking Ballista").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &CREATURE_TAX)]);
    let caster = Player::P0;
    for (provider_count, spell_count) in [(8, 16), (32, 16), (8, 32), (32, 32)] {
        let mut game = scenario(caster);
        game.state.players[caster.index()].mana = [0, 0, 0, 1, 0, provider_count + 3];
        for _ in 0..provider_count {
            spawn(&mut game, caster, provider, Zone::Battlefield);
            spawn(&mut game, caster.other(), provider, Zone::Battlefield);
        }
        let spells: Vec<_> = (0..spell_count)
            .map(|_| spawn(&mut game, caster, Card::HillGiant, Zone::Hand))
            .collect();
        Game::take_relation_reads();
        let actions = game.legal_actions();
        let reads = Game::take_relation_reads();
        assert!(
            spells
                .iter()
                .all(|&card| actions.contains(&Action::AnnounceCast { card }))
        );
        assert!(
            reads <= 12 * provider_count as usize + 8 * spell_count + 96,
            "{reads} relation reads for {provider_count} providers per seat and {spell_count} spells"
        );
        game.state.players[caster.index()].mana[5] -= 1;
        let actions = game.legal_actions();
        assert!(
            spells
                .iter()
                .all(|&card| !actions.contains(&Action::AnnounceCast { card }))
        );
    }
}
