//! Prototype uses copiable alternative characteristics, independently of casting cost.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

// The fixture overlay supplies rules; both mana costs and colors use real catalogue metadata.
const PHYSICAL: Card = Card::from_catalogue_id(2731); // Meteor Golem, {7}.
const SMALL: Card = Card::from_catalogue_id(2111); // Hydraulic Helper, {1}{U}.
const FORK: Card = Card::from_catalogue_id(10); // Shock.
const FRONT: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    extras: &CardExtras {
        prototype: Some(SMALL),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INSET: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    extras: &CardExtras {
        prototype_parent: Some(PHYSICAL),
        ..CardExtras::EMPTY
    },
    ..FRONT
};
const FORK_RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const MIMIC: Card = Card::from_catalogue_id(3027); // Opt.
const MIMIC_RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const SMALL_FROM_TOP: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastFromLibraryTop(
            CastFilter::ManaValueMaximum {
                maximum: 2,
                filter: &CastFilter::Any,
            },
        )],
    }],
    ..CardRules::EMPTY
};
const FREE_HAND: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FreeHandCast],
    }],
    ..CardRules::EMPTY
};

fn prototype(card: CardId) -> Action {
    Action::AnnouncePrototype {
        card,
        flash_surcharge: false,
    }
}

#[test]
fn prototype_payment_branches_keep_one_physical_card_and_reset_after_leaving() {
    let _rules = fixture_rules::activate(&[(PHYSICAL, &FRONT), (SMALL, &INSET)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = spawn(&mut game, p, PHYSICAL, Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    assert!(!game.legal_actions().iter().any(|a| matches!(a, Action::Cast { card: id, .. } | Action::AnnounceCast { card: id } if *id == card)));
    let action = prototype(card);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let before = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    let spell = &game.spell_characteristics()[0];
    assert_eq!(
        (spell.face, spell.physical_card),
        (CastFace::Prototype, PHYSICAL)
    );
    assert_eq!(
        (spell.mana_cost, spell.colors, spell.mana_value),
        ("{1}{U}", 2, 2)
    );
    assert_eq!(game.object_view(card).power, 3);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    let view = game.object_view(card);
    assert_eq!(
        (view.card, view.power, view.toughness, view.colors),
        (SMALL, 3, 2, 2)
    );
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    game.state.players[p.index()].mana[1] = 1;
    cast(&mut game, bounce, Some(Target::Card(card)));
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    assert_eq!(game.object_view(card).card, PHYSICAL);
    assert_eq!(game.object_view(card).colors, 0);
    drop(game);
    indexed.restore(&before).unwrap();
    indexed.state.players[p.index()].mana = [0, 0, 0, 0, 0, 7];
    reject(&mut indexed, prototype(card));
    cast(&mut indexed, card, None);
    assert_eq!(indexed.spell_characteristics()[0].mana_value, 7);
    settle(&mut indexed);
    let normal = indexed.object_view(card);
    assert_eq!(
        (normal.card, normal.power, normal.toughness),
        (PHYSICAL, 6, 4)
    );
}

#[test]
fn prototype_permission_uses_the_spell_characteristics_for_library_and_free_casts() {
    let _rules = fixture_rules::activate(&[
        (PHYSICAL, &FRONT),
        (SMALL, &INSET),
        (Card::GrizzlyBears, &SMALL_FROM_TOP),
        (Card::HillGiant, &FREE_HAND),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let top = spawn(&mut game, p, PHYSICAL, Zone::Library);
    reject(&mut game, prototype(top));
    spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: top });
    act(&mut game, prototype(top));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(top).card, SMALL);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let card = spawn(&mut game, p, PHYSICAL, Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    for face in [CastFace::Normal, CastFace::Prototype] {
        assert!(game.legal_actions().contains(&Action::AnnounceFree {
            card,
            face,
            flash_surcharge: false
        }));
    }
    act(
        &mut game,
        Action::AnnounceFree {
            card,
            face: CastFace::Prototype,
            flash_surcharge: false,
        },
    );
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    settle(&mut game);
    assert_eq!(game.object_view(card).power, 3);
    assert!(matches!(Game::new(Config {
        decks: [vec![SMALL; 7], vec![Card::Forest; 7]], seed: 1,
        starting_player: p, deck_rules: DeckRules::Freeform,
    }), Err(Error::InvalidDeck(reason)) if reason.contains("prototype")));
}

#[test]
fn prototype_copies_preserve_the_selected_size_color_and_mana_value() {
    let _rules = fixture_rules::activate(&[
        (PHYSICAL, &FRONT),
        (SMALL, &INSET),
        (FORK, &FORK_RULES),
        (MIMIC, &MIMIC_RULES),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = spawn(&mut game, p, PHYSICAL, Zone::Hand);
    let fork = spawn(&mut game, p, FORK, Zone::Hand);
    act(&mut game, prototype(card));
    pay(&mut game);
    cast(&mut game, fork, Some(Target::Spell(card)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.mana_value(), 2);
    let token = copy.source.unwrap().id;
    settle(&mut game);
    let view = game.object_view(token);
    assert!(view.is_token());
    assert_eq!((view.colors, view.power, view.toughness), (2, 3, 2));
    let mimic = spawn(&mut game, p, MIMIC, Zone::Hand);
    cast(&mut game, mimic, Some(Target::Card(card)));
    settle(&mut game);
    let copies: Vec<_> = (0..game.state.objects.len())
        .map(|id| game.object_view(id as CardId))
        .filter(|view| view.zone == Zone::Battlefield && view.is_token())
        .collect();
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|view| (
        view.colors,
        view.power,
        view.toughness,
        view.card.fixed_mana_value()
    ) == (2, 3, 2, 2)));
}

const METAMORPH_ENTRY: EntryCopySpec = EntryCopySpec {
    filters: &[BattlefieldFilter {
        kinds: 17,
        relation: 0,
        nonland: false,
        tapped: None,
        without: Keywords::NONE,
        subtype: None,
        max_mana: u32::MAX,
    }],
    optional: true,
};
const FULL_COPY: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    extras: &CardExtras {
        prototype: Some(SMALL),
        entry_copy: Some(METAMORPH_ENTRY),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_card_types: 17,
                base: Some((7, 7)),
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROTOTYPE_COPY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        prototype_parent: Some(PHYSICAL),
        entry_copy: Some(METAMORPH_ENTRY),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_card_types: 17,
                base: Some((3, 3)),
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn each_prototype_size_is_a_copiable_exception_on_a_nontargeted_artifact_copy() {
    let _rules = fixture_rules::activate(&[
        (PHYSICAL, &FULL_COPY),
        (SMALL, &PROTOTYPE_COPY),
        (MIMIC, &MIMIC_RULES),
    ]);
    let p = Player::P0;
    for small in [false, true] {
        let mut game = scenario(p);
        let target = put(&mut game, p, "Swiftfoot Boots", Zone::Battlefield);
        let wrong = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
        let physical = spawn(&mut game, p, PHYSICAL, Zone::Hand);
        if small {
            act(&mut game, prototype(physical));
            pay(&mut game);
        } else {
            cast(&mut game, physical, None);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let invalid = Action::ChooseEntryCopy {
            object: Some(game.object_ref(wrong)),
        };
        reject(&mut game, invalid);
        let copy = Action::ChooseEntryCopy {
            object: Some(game.object_ref(target)),
        };
        act(&mut game, copy);
        settle(&mut game);
        let size = if small { 3 } else { 7 };
        let view = game.object_view(physical);
        assert_eq!(view.name, "Swiftfoot Boots");
        assert_eq!(view.kinds & 17, 17);
        assert_eq!((view.power, view.toughness, view.colors), (size, size, 0));
        let mimic = spawn(&mut game, p, MIMIC, Zone::Hand);
        cast(&mut game, mimic, Some(Target::Card(physical)));
        settle(&mut game);
        let token = (0..game.state.objects.len())
            .map(|id| game.object_view(id as CardId))
            .find(|v| v.zone == Zone::Battlefield && v.is_token())
            .unwrap();
        assert_eq!(
            (token.name, token.kinds & 17, token.power, token.toughness),
            ("Swiftfoot Boots", 17, size, size)
        );
        game.move_object(physical, Zone::Hand);
        assert_eq!(game.object_view(physical).card, PHYSICAL);
    }
}
