//! Foretelling is a paid private action. Its later cast uses a separate permission.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BLUE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 0,
};
const WHITE: ManaCost = ManaCost {
    colored: [1, 0, 0, 0, 0, 0],
    generic: 0,
};
const CHARGER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForetellAnyTurnWithReduction(1)],
    }],
    ..CardRules::EMPTY
};
const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::HandNonlandsGainForetell {
            generic_reduction: 2,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YouForetell,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControllerForetoldCards),
        )],
    }],
    ..CardRules::EMPTY
};
const VARIABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfSpellWasForetold { skip: 2 },
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ChosenX),
            Instruction::Skip(1),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(WHITE),
        foretell_x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPIER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const NATIVE_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        foretell_cost: Some(BLUE),
        plot_cost: Some(BLUE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn hand_action(game: &Game, id: CardId) -> Action {
    Action::AnnounceForetell {
        object: game.object_ref(id),
    }
}
fn from_exile(object: ObjectRef, face: CastFace) -> Action {
    Action::AnnounceForetold {
        object,
        face,
        flash_surcharge: false,
    }
}
fn foretell_card(game: &mut Game, id: CardId) -> ObjectRef {
    let action = hand_action(game, id);
    act(game, action);
    choose(game, |a| matches!(a, Action::PayForetell { .. }));
    game.object_ref(id)
}
fn later_main(game: &mut Game, owner: Player, previous: u32) {
    for _ in 0..100 {
        if game.state.turn > previous
            && game.state.active == owner
            && game.state.step == Step::Main1
            && game.actor() == Some(owner)
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach owner's following main phase");
}
fn visible(game: &Game, viewer: Player, id: CardId) -> bool {
    game.observe(viewer).objects.iter().any(|o| o.id == id)
}

#[test]
fn charger_permissions_are_live_and_markers_are_anonymous_until_the_game_ends() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &CHARGER),
        (Card::HillGiant, &GRANT),
        (Card::from_name("Day of Judgment").unwrap(), &VARIABLE),
    ]);
    let active = Player::P0;
    let owner = active.other();
    let mut game = scenario(active);
    put(&mut game, owner, "Hill Giant", Zone::Battlefield);
    put(&mut game, active, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, owner, "Forest", Zone::Hand);
    let native = put(&mut game, owner, "Day of Judgment", Zone::Hand);
    let ordinary = put(&mut game, owner, "Divination", Zone::Hand);
    for id in [land, native, ordinary] {
        game.remember_public_hand(game.object_ref(id));
    }
    game.state.players[owner.index()].mana = [0; 6];
    act(&mut game, Action::Pass);
    let native_action = hand_action(&game, native);
    reject(&mut game, native_action.clone());
    let land_action = hand_action(&game, land);
    reject(&mut game, land_action);
    let first = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    reject(&mut game, native_action.clone()); // The remaining one mana is still due.
    let second = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &native_action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(owner, indexed.revision(), index)
        .unwrap();
    act(&mut game, native_action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.observe(owner).plot_payment.unwrap().cost,
        ManaCost::ZERO
    );
    assert!(game.observe(active).plot_payment.is_none());
    assert_eq!(game.state.players[owner.index()].life, 20);
    act(&mut game, Action::PayForetell { payment: [0; 6] });
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, 21);
    assert!(!visible(&game, active, native));
    assert!(!visible(&game, active, ordinary));
    assert!(visible(&game, active, land));
    if game.actor() != Some(owner) {
        act(&mut game, Action::Pass);
    }
    let ordinary_exile = foretell_card(&mut game, ordinary);
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].life, 23);
    let public = game.observe(active).foretold_cards;
    assert_eq!(public.len(), 2);
    assert!(
        public
            .iter()
            .all(|row| row.owner == owner && row.object.is_none())
    );
    assert_ne!(public[0].serial, public[1].serial);
    assert_eq!(
        game.observe(owner).foretold_cards[1].object,
        Some(ordinary_exile)
    );
    game.apply(owner, Action::Concede).unwrap();
    assert!(visible(&game, active, ordinary));
    assert!(
        game.observe(active)
            .foretold_cards
            .iter()
            .all(|row| row.object.is_some())
    );

    indexed.restore(&before).unwrap();
    let removal = put(&mut indexed, owner, "Unsummon", Zone::Hand);
    indexed.state.players[owner.index()].mana = BLUE.colored;
    cast(&mut indexed, removal, Some(Target::Card(second)));
    settle(&mut indexed);
    assert_eq!(indexed.object_view(second).zone, Zone::Hand);
    if indexed.actor() != Some(owner) {
        act(&mut indexed, Action::Pass);
    }
    reject(&mut indexed, native_action.clone());
    indexed.state.players[owner.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut indexed, native_action);
    assert_eq!(indexed.observe(owner).plot_payment.unwrap().cost.generic, 1);
    assert_eq!(indexed.object_view(first).zone, Zone::Battlefield);
}

#[test]
fn granted_face_costs_survive_the_grantor_and_preserve_both_mana_and_turn_restrictions() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let owner = Player::P0;
    let mut game = scenario(owner);
    let grantor = put(&mut game, owner, "Hill Giant", Zone::Battlefield);
    let lens = Card::from_name("Blex, Vexing Pest // Search for Blex").unwrap();
    let mdfc = spawn(&mut game, owner, lens, Zone::Hand);
    let x_card = put(&mut game, owner, "Silver Scrutiny", Zone::Hand);
    let ordinary = put(&mut game, owner, "Divination", Zone::Hand);
    let reminder = put(&mut game, owner, "Unsummon", Zone::Hand);
    let exiled = foretell_card(&mut game, mdfc);
    settle(&mut game);
    let x_card = foretell_card(&mut game, x_card);
    settle(&mut game);
    let previous = game.state.turn;
    reject(&mut game, from_exile(exiled, CastFace::Back));
    cast(&mut game, reminder, Some(Target::Card(grantor)));
    settle(&mut game);
    let ungranted = hand_action(&game, ordinary);
    reject(&mut game, ungranted);
    later_main(&mut game, owner, previous);
    let saved = game.snapshot();
    for (face, mana, wrong) in [
        (CastFace::Normal, [0, 0, 0, 0, 1, 0], CastFace::Back),
        (CastFace::Back, [0, 0, 2, 0, 0, 0], CastFace::Normal),
    ] {
        game.state.players[owner.index()].mana = mana;
        reject(&mut game, from_exile(exiled, wrong));
        act(&mut game, from_exile(exiled, face));
        pay(&mut game);
        let cast = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!((cast.face, cast.payment), (face, mana));
        assert!(cast.was_foretold);
        assert_eq!(game.observe(owner).foretold_cards.len(), 1);
        game.restore(&saved).unwrap();
    }
    game.state.players[owner.index()].mana = [0, 2, 0, 0, 0, 1];
    act(&mut game, from_exile(x_card, CastFace::Normal));
    reject(&mut game, Action::ChooseX { value: 4 });
    act(&mut game, Action::ChooseX { value: 3 });
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(3));
    assert_eq!(spell.cast.unwrap().payment, [0, 2, 0, 0, 0, 1]);
}

#[test]
fn a_foretold_card_and_its_spell_copy_take_independent_branches_for_double_x() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Day of Judgment").unwrap(), &VARIABLE),
        (Card::from_name("Negate").unwrap(), &COPIER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Day of Judgment", Zone::Hand);
    let copier = put(&mut g, p.other(), "Negate", Zone::Hand);
    let unmarked = put(&mut g, p, "Day of Judgment", Zone::Hand);
    let ordinary = g.snapshot();
    cast(&mut g, unmarked, None);
    assert!(!g.state.stack.last().unwrap().cast.unwrap().was_foretold);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);
    g.restore(&ordinary).unwrap();
    let exiled = foretell_card(&mut g, spell);
    let turn = g.state.turn;
    later_main(&mut g, p, turn);
    let original = g.snapshot();
    g.state.players[p.index()].mana = WHITE.colored;
    act(&mut g, from_exile(exiled, CastFace::Normal));
    reject(&mut g, Action::ChooseX { value: 1 });
    act(&mut g, Action::ChooseX { value: 0 });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);

    g.restore(&original).unwrap();
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 4];
    g.state.players[p.other().index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut g, from_exile(exiled, CastFace::Normal));
    reject(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    let original_cast = g.state.stack.last().unwrap();
    assert_eq!(original_cast.mana_value(), 4);
    assert_eq!(original_cast.cast.unwrap().payment, [1, 0, 0, 0, 0, 4]);
    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, copier, Some(Target::Spell(spell)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.x, Some(2));
    assert!(!copy.cast.unwrap().was_foretold);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.other().index()].life, 21);

    g.restore(&original).unwrap();
    g.grant_exile_play_permission(p, exiled, false);
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 2];
    act(&mut g, Action::AnnounceExile { card: spell });
    pay(&mut g);
    let paid = g.state.stack.last().unwrap().cast.unwrap();
    assert!(paid.was_foretold);
    assert_ne!(paid.method, CastMethod::Foretell);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
}

const TWO_BLUE: Mana = [0, 2, 0, 0, 0, 0];
const PRODUCE_FOR_INSTANT: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::Fixed(TWO_BLUE),
        quality: &ManaQuality {
            restriction: ManaRestriction::ForetellOrInstantSorcery,
            retention: ManaRetention::Turn,
            spell_bonus: ManaSpellBonus::None,
        },
    })],
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};
const HARBINGER_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[PRODUCE_FOR_INSTANT],
    ..CardRules::EMPTY
};
const NIKO_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(TWO_BLUE),
            quality: &ManaQuality {
                restriction: ManaRestriction::ForetellOrSpellWithForetell,
                retention: ManaRetention::Turn,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
        ..PRODUCE_FOR_INSTANT
    }],
    ..CardRules::EMPTY
};

fn funds_cast(g: &Game, card: CardId) -> bool {
    g.legal_actions().iter().any(|a| {
        matches!(a,
        Action::AnnounceCast { card: c } | Action::Cast { card: c, .. } if *c == card)
    })
}

#[test]
fn restricted_units_distinguish_the_private_action_from_plot_and_the_selected_spell() {
    let producer = Card::from_name("Short Bow").unwrap();
    let native = Card::from_name("Stormchaser Drake").unwrap();
    for (rules, spell_with_foretell) in [(&HARBINGER_MANA, false), (&NIKO_MANA, true)] {
        let _rules = fixture_rules::activate(&[
            (producer, rules),
            (native, &NATIVE_CREATURE),
            (Card::HillGiant, &GRANT),
        ]);
        for float_first in [false, true] {
            let p = Player::P1;
            let mut g = scenario(p);
            let source = spawn(&mut g, p, producer, Zone::Battlefield);
            let card = spawn(&mut g, p, native, Zone::Hand);
            let instant = put(&mut g, p, "Opt", Zone::Hand);
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
            let nonnative = put(&mut g, p, "Spectral Sailor", Zone::Hand);
            g.state.players[p.index()].mana = [0; 6];
            let produce = Action::ActivateMana {
                card: source,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: TWO_BLUE,
            };
            if float_first {
                act(&mut g, produce.clone());
            }
            assert_eq!(funds_cast(&g, instant), !spell_with_foretell);
            assert_eq!(funds_cast(&g, card), spell_with_foretell);
            // Dream Devourer grants foretell in hand only. It vanishes as
            // this creature becomes a spell, whichever casting permission is used.
            assert!(!funds_cast(&g, nonnative));
            reject(&mut g, Action::AnnouncePlot { card });
            let checkpoint = g.snapshot();
            let private_action = hand_action(&g, card);
            let i = g
                .legal_actions()
                .iter()
                .position(|a| a == &private_action)
                .unwrap();
            let mut indexed = g.clone();
            indexed.apply_index(p, indexed.revision(), i).unwrap();
            act(&mut g, private_action);
            assert_eq!(g.snapshot(), indexed.snapshot());
            if !float_first {
                act(&mut g, produce);
            }
            act(&mut g, Action::PayForetell { payment: TWO_BLUE });
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
            let object = g.object_ref(card);
            settle(&mut g);
            let turn = g.state.turn;
            later_main(&mut g, p, turn);
            assert_eq!(
                g.legal_actions()
                    .contains(&from_exile(object, CastFace::Normal)),
                spell_with_foretell
            );
            if spell_with_foretell {
                act(&mut g, from_exile(object, CastFace::Normal));
                choose(
                    &mut g,
                    |a| matches!(a, Action::ActivateMana { card, .. } if *card == source),
                );
                act(
                    &mut g,
                    Action::PayCosts {
                        payment: BLUE.colored,
                    },
                );
                assert!(g.state.stack.last().unwrap().cast.unwrap().was_foretold);
            }
            indexed.restore(&checkpoint).unwrap();
            assert_eq!(indexed.object_view(card).zone, Zone::Hand);
            assert!(indexed.observe(p.other()).foretold_cards.is_empty());
        }
    }
}

#[test]
fn foretelling_a_spell_front_grants_no_land_play_and_graveyard_targets_need_their_own_ability() {
    const RECOVER: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::HasForetell,
            }),
            &[Instruction::ReturnToHand],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Negate").unwrap();
    let native = Card::from_name("Day of Judgment").unwrap();
    let rules = fixture_rules::activate(&[
        (Card::HillGiant, &GRANT),
        (native, &VARIABLE),
        (spell, &RECOVER),
    ]);
    rules.pair_faces(Card::Divination, Card::Island);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let modal = put(&mut game, p, "Divination", Zone::Hand);
    let marked = foretell_card(&mut game, modal);
    settle(&mut game);
    let turn = game.state.turn;
    later_main(&mut game, p, turn);
    game.state.players[p.index()].mana = BLUE.colored;
    reject(&mut game, Action::PlayLandBack { card: modal });
    reject(&mut game, from_exile(marked, CastFace::Back));
    act(&mut game, from_exile(marked, CastFace::Normal));
    pay(&mut game);
    settle(&mut game);
    let recover = spawn(&mut game, p, spell, Zone::Hand);
    let eligible = spawn(&mut game, p, native, Zone::Graveyard);
    let enemy = spawn(&mut game, p.other(), native, Zone::Graveyard);
    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: recover });
    for invalid in [modal, enemy] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(eligible),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Hand);
    assert_eq!(game.object_view(modal).zone, Zone::Graveyard);
}

#[test]
fn a_granted_x_discount_covers_the_variable_base_but_never_an_exile_tax() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let scrutiny = put(&mut game, p, "Silver Scrutiny", Zone::Hand);
    let marked = foretell_card(&mut game, scrutiny);
    settle(&mut game);
    let turn = game.state.turn;
    later_main(&mut game, p, turn);
    put(&mut game, p.other(), "Aven Interrupter", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 1];
    reject(&mut game, from_exile(marked, CastFace::Normal));
    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 2];
    act(&mut game, from_exile(marked, CastFace::Normal));
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(2));
    assert_eq!(spell.cast.unwrap().payment, [0, 2, 0, 0, 0, 2]);
}
