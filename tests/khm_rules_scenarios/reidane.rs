//! Rules supplied by the two faces of Reidane.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const WINTER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSnowLandsEnterTapped],
    }],
    ..CardRules::EMPTY
};
const SNOW: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY_LAND_AS_SNOW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn only_opposing_snow_lands_enter_tapped_including_basics_and_prospective_copies() {
    let giant = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (giant, &WINTER),
        (Card::Island, &SNOW),
        (Card::GrizzlyBears, &COPY_LAND_AS_SNOW),
    ]);
    let owner = Player::P0;
    for actor in [owner, owner.other()] {
        let mut game = scenario(actor);
        spawn(&mut game, owner, giant, Zone::Battlefield);
        let snow = put(&mut game, actor, "Island", Zone::Hand);
        let ordinary = put(&mut game, actor, "Plains", Zone::Hand);
        let mut snow_branch = game.clone();
        act(&mut snow_branch, Action::PlayLand { card: snow });
        assert!(snow_branch.object_view(snow).snow);
        assert_eq!(snow_branch.object_view(snow).tapped, actor != owner);
        act(&mut game, Action::PlayLand { card: ordinary });
        assert!(!game.object_view(ordinary).tapped);
        let copy = put(&mut game, actor, "Grizzly Bears", Zone::Hand);
        cast(&mut game, copy, None);
        while game.state.pending == Pending::Priority {
            act(&mut game, Action::Pass);
        }
        let choice = Action::ChooseEntryCopy {
            object: Some(game.object_ref(ordinary)),
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        assert!(game.object_view(copy).snow);
        assert_ne!(game.object_view(copy).kinds & 2, 0);
        assert_eq!(game.object_view(copy).tapped, actor != owner);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::ChooseEntryCopy { object: None });
        settle(&mut indexed);
        assert_eq!(indexed.object_view(copy).card, Card::GrizzlyBears);
        assert_eq!(indexed.object_view(copy).kinds & 2, 0);
        assert!(!indexed.object_view(copy).tapped);
    }
}

const LEVY: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                minimum: 4,
                generic: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const GAIN_X: CardRules = CardRules {
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    ..CardRules::EMPTY
};
const ZERO: ManaCost = ManaCost {
    colored: [0; 6],
    generic: 0,
};
const FREE_ALTERNATIVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ZERO)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_declared_x_crosses_the_tax_threshold_independently_of_the_mana_paid() {
    let x_card = Card::from_name("Light Up the Night").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &LEVY), (x_card, &GAIN_X)]);
    let p = Player::P0;
    for controller in [p, p.other()] {
        let mut g = scenario(p);
        spawn(&mut g, controller, Card::HillGiant, Zone::Battlefield);
        let spell = spawn(&mut g, p, x_card, Zone::Hand);
        let original = g.snapshot();
        for (chosen, colorless) in [(2, 2), (3, 3), (3, 5)] {
            g.state.players[p.index()].mana = [0, 0, 0, 1, 0, colorless];
            act(&mut g, Action::AnnounceCast { card: spell });
            let taxed = controller != p && chosen >= 3;
            if colorless < chosen + 2 * u32::from(taxed) {
                reject(&mut g, Action::ChooseX { value: chosen });
            } else {
                act(&mut g, Action::ChooseX { value: chosen });
                pay(&mut g);
                let item = g.state.stack.last().unwrap();
                assert_eq!(item.mana_value(), u64::from(chosen + 1));
                assert_eq!(
                    item.cast.unwrap().payment,
                    [0, 0, 0, 1, 0, chosen + 2 * u32::from(taxed)]
                );
                settle(&mut g);
                assert_eq!(g.state.players[p.index()].life, 20 + i128::from(chosen));
            }
            g.restore(&original).unwrap();
        }
    }
}

#[test]
fn an_expensive_noncreature_reverse_face_pays_the_increase_even_at_a_zero_alternative_price() {
    let spell = Card::from_name("Day of Judgment").unwrap();
    let provider = Card::from_name("Serra Angel").unwrap();
    let scope = fixture_rules::activate(&[(provider, &LEVY), (spell, &FREE_ALTERNATIVE)]);
    let creature = Card::from_name("Solemn Simulacrum").unwrap();
    scope.pair_faces(creature, spell);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p.other(), provider, Zone::Battlefield);
    let card = spawn(&mut g, p, creature, Zone::Hand);
    let free_face = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Back,
        cost: ZERO,
        flash_surcharge: false,
        origin: rustmage::PaidCastOrigin::Ordinary,
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, free_face.clone());
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut front = g.clone();
    act(&mut g, free_face);
    pay(&mut g);
    let item = g.state.stack.last().unwrap();
    assert_eq!(item.source.unwrap().card, spell);
    assert_eq!(item.mana_value(), 4);
    assert_eq!(item.cast.unwrap().payment, [0, 0, 0, 0, 0, 2]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 21);

    front.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    act(&mut front, Action::AnnounceCast { card });
    pay(&mut front);
    let original = front.state.stack.last().unwrap();
    assert_eq!(original.source.unwrap().card, creature);
    assert_eq!(original.mana_value(), 4);
    assert_eq!(original.cast.unwrap().payment, [0, 0, 0, 0, 0, 4]);
}
