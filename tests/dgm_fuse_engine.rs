//! CR 702.102 with scoped spell programs on existing split identities.
use crate::{forks::branch, passes, pay_if_pending, support::*, target_card};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SPLIT: Card = Card::from_catalogue_id(16539); // Fire // Ice, {1}{R} // {1}{U}.
const FUSE: &CardExtras = &CardExtras {
    split_faces: Some([
        Card::from_catalogue_id(16540),
        Card::from_catalogue_id(16541),
    ]),
    fuse: true,
    ..CardExtras::EMPTY
};
const GROUPED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::grow(Subject::Targets, -2, -2),
            Instruction::SelectGroup(1),
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 3, 3),
            Instruction::draw(1),
        ],
    ),
    extras: FUSE,
    ..CardRules::EMPTY
};
const SIMPLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(1), Instruction::draw(1)],
    ),
    extras: FUSE,
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellTax(1)],
    }],
    ..CardRules::EMPTY
};

fn split(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

fn free(card: CardId, face: CastFace) -> Action {
    Action::AnnounceFree {
        card,
        face,
        flash_surcharge: false,
    }
}

fn json_choice(action: Action, field: &str, expected: &str) -> Action {
    let wire = serde_json::to_value(&action).unwrap();
    assert_eq!(wire[field], expected);
    let decoded = serde_json::from_value::<Action>(wire).unwrap();
    assert_eq!(decoded, action);
    decoded
}

fn choose_groups(game: &mut Game, targets: &[CardId]) {
    for &id in targets {
        branch(game, target_card(id));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        branch(game, Action::FinishTargets);
    }
}

#[test]
fn combined_cost_is_paid_once_and_both_groups_can_target_one_creature() {
    let _rules = fixture_rules::activate(&[(SPLIT, &GROUPED), (Card::HillGiant, &TAX)]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, SPLIT, Zone::Hand);
    let both = json_choice(split(card, SplitHalf::Both), "half", "Both");
    reject(&mut g, both.clone()); // No legal creature.
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let base = ManaCost {
        colored: [0, 1, 0, 1, 0, 0],
        generic: 2,
    };
    assert_eq!(SPLIT.cost(), (base.colored, base.generic));
    assert_eq!(SPLIT.cost_options().collect::<Vec<_>>(), [base]);
    let paid = [0, 1, 0, 1, 0, 3];
    for short in [[0, 0, 0, 1, 0, 4], [0, 1, 0, 0, 0, 4], [0, 1, 0, 1, 0, 2]] {
        g.state.players[P.index()].mana = short;
        reject(&mut g, both.clone());
    }
    g.state.players[P.index()].mana = paid;
    reject(&mut g, Action::AnnounceCast { card });
    let hand = g.object_ref(card);
    let choices = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::AnnounceSplit { .. }))
        .collect::<Vec<_>>();
    assert_eq!(
        choices,
        [SplitHalf::Left, SplitHalf::Right, SplitHalf::Both].map(|half| split(card, half))
    );
    branch(&mut g, both);
    choose_groups(&mut g, &[bear, bear]);
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 1, 0, 2],
        },
    );
    branch(&mut g, Action::PayCosts { payment: paid });
    let stack = g.object_ref(card);
    assert_ne!(stack, hand);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.players[P.index()].instant_sorcery_cast_this_turn, 1);
    assert_eq!(g.state.stack.len(), 1);
    let spell = &g.spell_characteristics()[0];
    assert_eq!(spell.object, stack);
    assert_eq!(spell.physical_card, SPLIT);
    assert_eq!(spell.face, CastFace::Fused);
    assert_eq!(spell.name, "Fire // Ice");
    assert_eq!(spell.mana_cost, "{1}{R} // {1}{U}");
    assert_eq!((spell.colors, spell.mana_value), (10, 4));
    assert_eq!(g.state.stack[0].cast.unwrap().payment, paid);
    // The 2/2 survives its intermediate 0/0 state and ends untapped.
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 3));
    assert!(!g.object_view(bear).tapped);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).card, SPLIT);
    assert_ne!(g.object_ref(card), stack);
}

#[test]
fn illegal_roles_are_skipped_and_a_returned_object_is_a_new_target() {
    let _rules = fixture_rules::activate(&[(SPLIT, &GROUPED)]);
    let mut game = scenario(P);
    let card = spawn(&mut game, P, SPLIT, Zone::Hand);
    let a = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let b = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, split(card, SplitHalf::Both));
    choose_groups(&mut game, &[a, b]);
    pay(&mut game);
    for (lose_left, lose_right) in [(true, false), (false, true), (true, true)] {
        let mut g = game.clone();
        if lose_left {
            g.move_object(a, Zone::Exile);
            g.move_object(a, Zone::Battlefield);
        }
        if lose_right {
            g.move_object(b, Zone::Hand);
        }
        settle(&mut g);
        assert_eq!(stats(&g, a), if lose_left { (3, 3) } else { (1, 1) });
        assert_eq!(g.object_view(a).tapped, !lose_left);
        if !lose_right {
            assert_eq!(stats(&g, b), (5, 5));
        }
        // The untargeted draw also fails when there is no legal target.
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if lose_left && lose_right { 0 } else { 1 }
        );
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn copies_keep_both_halves_and_retarget_one_group_without_casting_again() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::InstantSorcery,
                ordinal: None,
            },
            &[Instruction::COPY_SPELL],
        )],
        ..CardRules::EMPTY
    };
    let watcher = Card::from_name("Banishing Light").unwrap();
    let _rules = fixture_rules::activate(&[(SPLIT, &GROUPED), (watcher, &OBSERVER)]);
    let mut g = scenario(P);
    spawn(&mut g, P, watcher, Zone::Battlefield);
    let card = spawn(&mut g, P, SPLIT, Zone::Hand);
    let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    act(&mut g, split(card, SplitHalf::Both));
    choose_groups(&mut g, &[a, a]);
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    let copy = g.retarget_view().unwrap().item;
    assert!(copy.is_copy);
    let receipt = copy.cast.unwrap();
    assert_eq!(receipt.payment, [0; 6]);
    assert_eq!(receipt.face, CastFace::Fused);
    assert_eq!(copy.mana_value(), 4);
    assert_eq!(copy.targets[0].object, copy.targets[1].object);
    assert_ne!(copy.targets[0].group, copy.targets[1].group);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(b),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    assert_eq!(g.state.stack[0].targets[1].target, Target::Card(a));
    assert_eq!(g.state.stack[1].targets[1].target, Target::Card(b));
    settle(&mut g);
    assert_eq!(stats(&g, a), (2, 2));
    assert_eq!(stats(&g, b), (5, 5));
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[P.index()].instant_sorcery_cast_this_turn, 1);
}

#[test]
fn only_the_casters_hand_can_offer_both_halves() {
    let _rules = fixture_rules::activate(&[(SPLIT, &SIMPLE)]);
    let mut g = scenario(P);
    let provider = put(&mut g, P, "One with the Multiverse", Zone::Battlefield);
    let permission = g.object_ref(provider);
    let hand = spawn(&mut g, P, SPLIT, Zone::Hand);
    let other = spawn(&mut g, Q, SPLIT, Zone::Hand);
    let top = spawn(&mut g, P, SPLIT, Zone::Library);
    let exile = spawn(&mut g, P, SPLIT, Zone::Exile);
    g.grant_exile_play_permission(P, g.object_ref(exile), false);
    let grave = spawn(&mut g, P, SPLIT, Zone::Graveyard);
    g.grant_graveyard_permission(P, g.object_ref(grave), GraveyardCastKind::Flashback);
    let ordinary = put(&mut g, P, "Dead // Gone", Zone::Hand);
    let limited = |card, face| Action::AnnounceFreeFromPermission {
        card,
        face,
        permission,
        flash_surcharge: false,
    };
    for id in [other, top, grave, exile, ordinary] {
        reject(&mut g, split(id, SplitHalf::Both));
        reject(&mut g, limited(id, CastFace::Fused));
    }
    for id in [top, exile, hand] {
        assert!(g.legal_actions().contains(&split(id, SplitHalf::Right)));
    }
    let flashback = |half| Action::AnnounceSplit {
        card: grave,
        half,
        method: CastMethod::GrantedFlashback,
        flash_surcharge: false,
    };
    assert!(g.legal_actions().contains(&flashback(SplitHalf::Right)));
    reject(&mut g, flashback(SplitHalf::Both));
    assert!(
        g.legal_actions()
            .contains(&limited(top, CastFace::SplitRight))
    );
    branch(&mut g, limited(hand, CastFace::Fused));
    pay_if_pending(&mut g);
    let cast = g.state.stack[0].cast.unwrap();
    assert_eq!((cast.origin, cast.method), (Zone::Hand, CastMethod::Free));
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn free_hand_offers_waive_the_combined_price_but_keep_the_tax() {
    let _rules = fixture_rules::activate(&[(SPLIT, &SIMPLE), (Card::HillGiant, &TAX)]);
    for temporary in [false, true] {
        let mut g = scenario(P);
        let card = spawn(&mut g, P, SPLIT, Zone::Hand);
        put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        if temporary {
            g.grant_free_hand_cast_this_turn(P);
        } else {
            put(&mut g, P, "Omniscience", Zone::Battlefield);
        }
        let action = json_choice(free(card, CastFace::Fused), "face", "Fused");
        g.state.players[P.index()].mana = [0; 6];
        reject(&mut g, action.clone());
        let tax = [0, 0, 0, 0, 0, 1];
        g.state.players[P.index()].mana = tax;
        reject(&mut g, free(card, CastFace::Normal));
        reject(&mut g, split(card, SplitHalf::Both));
        branch(&mut g, action);
        branch(&mut g, Action::PayCosts { payment: tax });
        let cast = g.state.stack[0].cast.unwrap();
        assert_eq!(cast.face, CastFace::Fused);
        assert_eq!(cast.payment, tax);
        settle(&mut g);
        assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    }
}

#[test]
fn during_resolution_the_mana_value_budget_sees_the_proposed_spell() {
    const fn offer<const MAXIMUM: u16>() -> CardRules {
        CardRules {
            effect: Effect::Spell(
                TargetPlan::NONE,
                const { &[Instruction::CastHandFreeUpTo(AmountValue::Fixed(MAXIMUM))] },
            ),
            ..CardRules::EMPTY
        }
    }
    const BELOW: CardRules = offer::<3>();
    const EXACT: CardRules = offer::<4>();
    let spell = Card::from_name("Divination").unwrap();
    for (rules, enough) in [(&BELOW, false), (&EXACT, true)] {
        let _rules = fixture_rules::activate(&[(SPLIT, &SIMPLE), (spell, rules)]);
        let mut g = scenario(P);
        let card = spawn(&mut g, P, SPLIT, Zone::Hand);
        let object = g.object_ref(card);
        let source = spawn(&mut g, P, spell, Zone::Hand);
        // Ice still needs a permanent target when its mana cost is waived.
        put(&mut g, Q, "Island", Zone::Battlefield);
        cast(&mut g, source, None);
        passes(&mut g);
        assert!(g.observe(Q).resolution_free_casts.is_none());
        let offer = |face| Action::CastFreeDuringResolution { object, face };
        assert!(g.legal_actions().contains(&offer(CastFace::SplitLeft)));
        assert!(g.legal_actions().contains(&offer(CastFace::SplitRight)));
        let action = json_choice(offer(CastFace::Fused), "face", "Fused");
        if enough {
            branch(&mut g, action);
            pay_if_pending(&mut g);
            branch(&mut g, Action::FinishResolutionCasts);
            assert_eq!(g.state.stack[0].cast.unwrap().face, CastFace::Fused);
            assert_eq!(g.state.stack[0].cast.unwrap().payment, [0; 6]);
            settle(&mut g);
            assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
        } else {
            reject(&mut g, action);
            branch(&mut g, Action::FinishResolutionCasts);
            assert_eq!(g.object_ref(card), object);
        }
    }
}

#[test]
fn repeated_mana_symbols_are_preserved_and_individual_halves_keep_their_own_cost() {
    const ROOT: Card = Card::from_catalogue_id(16530); // Dead // Gone, {R} // {2}{R}.
    const REPEATED: CardRules = CardRules {
        extras: &CardExtras {
            split_faces: Some([
                Card::from_catalogue_id(16531),
                Card::from_catalogue_id(16532),
            ]),
            fuse: true,
            ..CardExtras::EMPTY
        },
        ..SIMPLE
    };
    let _rules = fixture_rules::activate(&[(ROOT, &REPEATED)]);
    let mut g = scenario(P);
    let card = spawn(&mut g, P, ROOT, Zone::Hand);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 3];
    reject(&mut g, split(card, SplitHalf::Both));
    let mut single = g.clone();
    act(&mut single, split(card, SplitHalf::Left));
    choose_groups(&mut single, &[bear]);
    pay(&mut single);
    let half = &single.spell_characteristics()[0];
    assert_eq!((half.name, half.mana_value), ("Dead", 1));
    assert_eq!(half.face, CastFace::SplitLeft);
    settle(&mut single);
    assert_eq!(single.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(single.object_view(card).card, ROOT);

    let paid = [0, 0, 0, 2, 0, 2];
    g.state.players[P.index()].mana = paid;
    act(&mut g, split(card, SplitHalf::Both));
    branch(&mut g, Action::PayCosts { payment: paid });
    assert_eq!(g.state.stack[0].mana_value(), 4);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
}

#[test]
fn four_target_roles_have_bounded_menus_and_share_one_automatic_payment() {
    const FOUR: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::graveyard(1, TargetRelation::Any)),
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::Any),
            ]),
            &[Instruction::SelectGroup(3), Instruction::damage(1)],
        ),
        extras: FUSE,
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(SPLIT, &FOUR)]);
    for width in [8, 128, 512] {
        let mut g = scenario(P);
        g.state.players[P.index()].mana = [0; 6];
        let card = spawn(&mut g, P, SPLIT, Zone::Hand);
        let both = split(card, SplitHalf::Both);
        let own = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let grave = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
        for _ in 0..width {
            put(&mut g, P, "Hill Giant", Zone::Battlefield);
            put(&mut g, Q, "Hill Giant", Zone::Graveyard);
        }
        let [green, red, other, spare] = ["Forest", "Mountain", "Forest", "Forest"]
            .map(|name| put(&mut g, P, name, Zone::Battlefield));
        // A third generic source cannot replace the missing blue symbol.
        let bound = 65_536 + 4_096 * g.state.objects.len();
        Game::limit_next_legality_check(bound);
        let missing = g.legal_action_space();
        assert!(!missing.manual_actions && !missing.choices.contains(&both));
        reject(&mut g, both.clone());

        let blue = put(&mut g, P, "Island", Zone::Battlefield);
        Game::limit_next_legality_check(bound);
        let payable = g.legal_action_space();
        assert!(!payable.manual_actions && payable.choices.contains(&both));
        act(&mut g, both);
        for id in [grave, own, own, own] {
            // Each singleton role can scan candidate pools only a fixed number
            // of times, independently of the number of other eligible objects.
            Game::take_target_walks();
            Game::limit_next_legality_check(bound);
            let menu = g.legal_action_space();
            let walks = Game::take_target_walks();
            assert!(!menu.manual_actions && menu.choices.contains(&target_card(id)));
            assert!(
                walks <= 16,
                "{width} candidates required {walks} pool traversals"
            );
            act(&mut g, target_card(id));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        let attempt = g.observe(P).attempt.unwrap().attempt_id;
        let before = g.snapshot();
        let paid = g
            .auto_pay_mana(P, g.revision(), attempt, &Default::default())
            .unwrap();
        if width == 8 {
            assert_eq!(paid.status, rustmage::AutoTapStatus::Completed);
            assert_eq!(
                paid.actions
                    .iter()
                    .filter(|a| matches!(a, Action::TapMana { .. }))
                    .count(),
                4
            );
        } else {
            // Auto-tap hands mixed boards above 32 permanents back to the payer.
            assert_eq!(paid.status, rustmage::AutoTapStatus::NeedsDecision);
            assert!(paid.actions.is_empty());
            assert_eq!(g.snapshot(), before);
            for card in [green, red, other, blue] {
                act(&mut g, Action::TapMana { card });
            }
            pay(&mut g);
        }
        let lands = [green, red, other, spare, blue];
        assert_eq!(
            lands.iter().filter(|&&id| g.object_view(id).tapped).count(),
            4
        );
        assert_eq!(g.state.stack[0].cast.unwrap().payment, [0, 1, 0, 1, 2, 0]);
        assert_eq!(g.state.stack[0].targets.len(), 4);
        settle(&mut g);
        assert_eq!(g.object_view(own).damage, 1);
    }
}
