//! Surge is a choice of printed price, separate from the amount actually paid.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FIXED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::RED,
            x_symbols: 0,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfSurged,
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
const VARIABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::Any),
        &[
            Instruction::damage_amount(AmountValue::ChosenX),
            Instruction::IfPrintedManaAlternative {
                cost: ManaCost::RED,
                paid: true,
                skip: 1,
            },
            Instruction::gain_life(1),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Surge {
            mana: ManaCost::RED,
            x_symbols: 1,
        }],
    }],
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn surge(game: &Game, id: CardId, origin: PaidCastOrigin) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(id),
        face: CastFace::Normal,
        cost: ManaCost::RED,
        flash_surcharge: false,
        origin,
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn qualify(game: &mut Game, actor: Player) {
    let first = put(game, actor, "Grizzly Bears", Zone::Hand);
    cast(game, first, None);
    settle(game);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn a_countered_spell_qualifies_its_caster_and_turn_reset_clears_the_permission() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &FIXED)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let route = surge(&game, card, PaidCastOrigin::Ordinary);
    reject(&mut game, route.clone());
    act(&mut game, Action::Pass);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p)));
    settle(&mut game);
    reject(&mut game, route.clone());

    let first = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    let deny = put(&mut game, p.other(), "Essence Scatter", Zone::Hand);
    cast(&mut game, deny, Some(Target::Spell(first)));
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut game, route.clone());
    game.state.players[p.index()].mana = ManaCost::RED.colored;
    reject(&mut game, Action::AnnounceCast { card });
    assert!(game.legal_actions().contains(&route));
    game.begin_turn();
    game.state.players[p.index()].mana = [8; 6];
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 0);
    reject(&mut game, route);
}

#[test]
fn only_the_printed_alternative_qualifies_the_entry_and_its_spell_copy() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SpellAlternativeManaCost(
                ManaCost::RED,
            )],
        }],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Hedron Archive").unwrap();
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &FIXED), (provider, &PROVIDER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    qualify(&mut game, p);
    let card = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let engine = put(&mut game, p, "Lithoform Engine", Zone::Battlefield);
    let external = spawn(&mut game, p, provider, Zone::Battlefield);
    let route = surge(&game, card, PaidCastOrigin::Ordinary);
    let other = Action::AnnounceCastWithManaAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        provider: game.object_ref(external),
        cost: ManaCost::RED,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let saved = game.snapshot();
    for choice in [Action::AnnounceCast { card }, other] {
        act(&mut game, choice);
        pay(&mut game);
        assert_eq!(
            game.state.stack[0].cast.unwrap().printed_mana_alternative,
            None
        );
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 20);
        game.restore(&saved).unwrap();
    }
    act(&mut game, route);
    pay(&mut game);
    assert_eq!(
        game.state.stack[0].cast.unwrap().payment,
        ManaCost::RED.colored
    );
    act(
        &mut game,
        Action::AnnounceActivate {
            card: engine,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(card),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().payment, [0; 6]);
    assert_eq!(
        copy.cast.unwrap().printed_mana_alternative,
        Some(ManaCost::RED)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 26);
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 2);
    game.move_object(card, Zone::Exile);
    game.move_object(card, Zone::Battlefield);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 26);
}

#[test]
fn surge_pays_one_x_but_preserves_both_printed_symbols_and_each_target() {
    let printed = Card::from_name("Release the Gremlins").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &VARIABLE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    qualify(&mut game, p);
    let creature = put(&mut game, p.other(), "Aegis Turtle", Zone::Battlefield);
    let card = spawn(&mut game, p, printed, Zone::Hand);
    let budget = [0, 0, 0, 1, 0, 4];
    game.state.players[p.index()].mana = budget;
    let route = surge(&game, card, PaidCastOrigin::Ordinary);
    let saved = game.snapshot();
    for (action, maximum, bonus) in [(Action::AnnounceCast { card }, 2, 0), (route.clone(), 4, 1)] {
        act(&mut game, action);
        let view = game.observe(p).x_choice.unwrap();
        assert!(view.contains(0) && view.contains(maximum));
        assert!(game.observe(p.other()).x_choice.is_none());
        reject(&mut game, Action::ChooseX { value: maximum + 1 });
        act(&mut game, Action::ChooseX { value: maximum });
        let target = Action::ChooseTarget {
            target: Target::Player(p.other()),
        };
        act(&mut game, target.clone());
        reject(&mut game, target);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        finish_targets(&mut game);
        reject(
            &mut game,
            Action::PayCosts {
                payment: ManaCost::RED.colored,
            },
        );
        act(&mut game, Action::PayCosts { payment: budget });
        let spell = &game.state.stack[0];
        assert_eq!(spell.x, Some(maximum));
        assert_eq!(spell.mana_value(), 1 + 2 * u64::from(maximum));
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 20 + bonus);
        assert_eq!(
            game.state.players[p.other().index()].life,
            20 - i128::from(maximum)
        );
        assert_eq!(game.object_view(creature).damage, i128::from(maximum));
        game.restore(&saved).unwrap();
    }
    act(&mut game, route);
    act(&mut game, Action::ChooseX { value: 0 });
    finish_targets(&mut game);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}

#[test]
fn a_taxed_exile_cast_and_spell_copy_keep_the_chosen_surge_and_x() {
    let printed = Card::from_name("Release the Gremlins").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &VARIABLE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, printed, Zone::Exile);
    let teacher = put(&mut game, p, "Teach by Example", Zone::Hand);
    cast(&mut game, teacher, None);
    settle(&mut game);
    put(&mut game, p.other(), "Aven Interrupter", Zone::Battlefield);
    put(&mut game, p, "Goblin Electromancer", Zone::Battlefield);
    let route = surge(&game, spell, PaidCastOrigin::Ordinary);
    reject(&mut game, route.clone());
    game.grant_exile_play_permission(p, game.object_ref(spell), false);
    let budget = [0, 0, 0, 1, 0, 3];
    game.state.players[p.index()].mana = budget;
    act(&mut game, route);
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    finish_targets(&mut game);
    act(&mut game, Action::PayCosts { payment: budget });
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
    assert_eq!(copy.x, Some(2));
    assert_eq!(copy.mana_value(), 5);
    assert_eq!(
        copy.cast.unwrap().printed_mana_alternative,
        Some(ManaCost::RED)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 2);
}

#[test]
fn a_paid_cast_during_resolution_can_surge_but_a_free_cast_cannot() {
    const PAID: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileTopMayCastPaid]),
        ..CardRules::EMPTY
    };
    const FREE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ExileTopCastFree {
                amount: AmountValue::Fixed(1),
                kinds: INSTANT_OR_SORCERY,
            }],
        ),
        ..CardRules::EMPTY
    };
    let printed = Card::from_name("Release the Gremlins").unwrap();
    let offer = Card::from_name("Opt").unwrap();
    let p = Player::P1;
    for (rules, paid) in [(&PAID, true), (&FREE, false)] {
        let _fixture = fixture_rules::activate(&[(printed, &VARIABLE), (offer, rules)]);
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, printed, Zone::Library);
        let opt = spawn(&mut game, p, offer, Zone::Hand);
        cast(&mut game, opt, None);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::ResolutionCasts { player: p });
        let route = surge(&game, spell, PaidCastOrigin::PaidResolution);
        if paid {
            act(&mut game, route);
            act(&mut game, Action::ChooseX { value: 2 });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
        } else {
            reject(&mut game, route);
            let object = game.object_ref(spell);
            act(
                &mut game,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            reject(&mut game, Action::ChooseX { value: 1 });
        }
        finish_targets(&mut game);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
        }
        let item = game.state.stack.last().unwrap();
        assert_eq!(item.x, Some(if paid { 2 } else { 0 }));
        let cast = item.cast.unwrap();
        assert_eq!(cast.payment.iter().sum::<u32>(), if paid { 3 } else { 0 });
        assert_eq!(cast.printed_mana_alternative, paid.then_some(ManaCost::RED));
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if paid { 21 } else { 20 }
        );
        assert_eq!(
            game.state.players[p.other().index()].life,
            if paid { 18 } else { 20 }
        );
    }
}

#[test]
fn surge_is_the_only_fundable_x_when_the_zero_value_is_forbidden() {
    let printed = Card::from_name("Release the Gremlins").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &VARIABLE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    qualify(&mut game, p);
    let card = spawn(&mut game, p, printed, Zone::Hand);
    game.prohibit_opponent_cast_value(p.other(), 1);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut game, Action::AnnounceCast { card });
    let route = surge(&game, card, PaidCastOrigin::Ordinary);
    assert!(game.legal_actions().contains(&route));
    act(&mut game, route);
    let domain = game.observe(p).x_choice.unwrap();
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 1,
            maximum: 1
        }]
    );
    assert!(domain.alternating.is_empty());
    reject(&mut game, Action::ChooseX { value: 0 });
    act(&mut game, Action::ChooseX { value: 1 });
    finish_targets(&mut game);
    pay(&mut game);
    assert_eq!(game.state.stack[0].mana_value(), 3);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
}

#[test]
fn the_only_fundable_x_is_offered_on_a_paid_copy_during_resolution() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                0,
                TargetRelation::Any,
            ))),
            &[Instruction::ExileTargetCopyCastPaid],
        ),
        ..CardRules::EMPTY
    };
    let printed = Card::from_name("Release the Gremlins").unwrap();
    let _fixture = fixture_rules::activate(&[(printed, &VARIABLE), (Card::Divination, &COPY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let original = spawn(&mut game, p.other(), printed, Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(original)));
    game.prohibit_opponent_cast_value(p.other(), 1);
    let budget = [0, 0, 0, 1, 0, 1];
    game.state.players[p.index()].mana = budget;
    pass_pair(&mut game);
    let copy = game.state.resolution_free_casts.as_ref().unwrap().remaining[0];
    assert_ne!(copy.card, original);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    let route = surge(&game, copy.card, PaidCastOrigin::PaidResolution);
    assert!(game.legal_actions().contains(&route));
    act(&mut game, route);
    let domain = game.observe(p).x_choice.unwrap();
    assert_eq!(
        domain.intervals,
        [XInterval {
            minimum: 1,
            maximum: 1
        }]
    );
    assert!(domain.alternating.is_empty());
    act(&mut game, Action::ChooseX { value: 1 });
    finish_targets(&mut game);
    act(&mut game, Action::PayCosts { payment: budget });
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.mana_value(), 3);
    assert_eq!(
        item.cast.unwrap().printed_mana_alternative,
        Some(ManaCost::RED)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
    assert_eq!(game.state.players[p.index()].spells_cast_this_turn, 2);
}
