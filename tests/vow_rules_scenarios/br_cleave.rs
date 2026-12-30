use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const ANY: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Any));
const CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE));
const CLEAVABLE: CardRules = CardRules {
    effect: Effect::Spell(CREATURE, &[Instruction::damage(1)]),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
            },
            x_symbols: 1,
            targets: ANY,
            program: &[Instruction::Damage {
                amount: AmountValue::ChosenX,
                mode: DamageMode::Normal,
            }],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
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

fn cleave(card: CardId, origin: PaidCastOrigin) -> Action {
    Action::AnnounceCleave {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        origin,
    }
}

#[test]
fn alternate_targets_and_x_cost_survive_copy_without_becoming_a_mode_or_changing_mana_value() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CLEAVABLE), (Card::Shock, &COPY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let copy = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [1, 0, 0, 1, 0, 3];
    reject(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, cleave(spell, PaidCastOrigin::Ordinary));
    reject(&mut game, Action::ChooseX { value: 5 });
    let mut branch = game.clone();
    act(&mut branch, Action::ChooseX { value: 0 });
    act(&mut game, Action::ChooseX { value: 3 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 3],
        },
    );
    let original = game.state.stack.last().unwrap();
    assert_eq!(original.x, Some(3));
    assert_eq!(original.mode, None);
    assert_eq!(original.mana_value(), 3);
    assert_eq!(original.cast.unwrap().method, CastMethod::Cleave);
    cast(&mut game, copy, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copied = game.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_eq!(
        (copied.mana_value(), copied.x, copied.mode),
        (3, Some(3), None)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 14);
}

#[test]
fn free_resolution_offer_uses_the_printed_program_and_excludes_cleave() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CLEAVABLE), (Card::Shock, &FREE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Divination", Zone::Library);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let offer = put(&mut game, p, "Shock", Zone::Hand);
    game.state.players[p.index()].mana = [1, 0, 0, 1, 0, 3];
    cast(&mut game, offer, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player: p });
    reject(&mut game, cleave(spell, PaidCastOrigin::PaidResolution));
    choose(&mut game, |action| {
        matches!(action, Action::CastExiledDuringResolution { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 1);
}

#[test]
fn cleave_spends_a_specific_once_per_turn_library_top_permission_on_commit() {
    const TOP: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::LookAtLibraryTop,
                StaticAbilityFragment::CastInstantSorceryFromLibraryTopOnceEachTurn,
            ],
        }],
        ..CardRules::EMPTY
    };
    let provider = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &CLEAVABLE), (provider, &TOP)]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p, provider, Zone::Battlefield);
    let next = put(&mut game, p, "Divination", Zone::Library);
    let first = put(&mut game, p, "Divination", Zone::Library);
    game.state.players[p.index()].mana = [2, 0, 0, 0, 0, 2];
    let cast_top = |action: &Action| {
        matches!(
            action,
            Action::AnnounceLibraryTop {
                method: CastMethod::Cleave,
                ..
            }
        )
    };
    let available: Vec<_> = game.legal_actions().into_iter().filter(cast_top).collect();
    assert_eq!(available.len(), 1);
    assert!(
        matches!(available[0], Action::AnnounceLibraryTop { object, .. } if object == game.object_ref(first))
    );
    let saved = game.snapshot();
    act(&mut game, available[0].clone());
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert_eq!(game.object_view(next).zone, Zone::Library);
    assert!(!game.legal_actions().iter().any(cast_top));
    game.restore(&saved).unwrap();
    assert!(game.legal_actions().contains(&available[0]));
}

#[test]
fn revealed_hand_is_public_but_only_eligible_nonlands_are_mandatory_discard_choices() {
    const PLAYER: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT));
    const FUGUE: CardRules = CardRules {
        effect: Effect::Spell(
            PLAYER,
            &[Instruction::RevealHandDiscardAtMost {
                excluded_kinds: 2,
                maximum: 2,
            }],
        ),
        extras: &CardExtras {
            cleave: Some(&CleaveSpec {
                mana: ManaCost::ZERO,
                x_symbols: 0,
                targets: PLAYER,
                program: &[Instruction::RevealHandDiscard { excluded_kinds: 2 }],
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &FUGUE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let fugue = put(&mut game, p, "Divination", Zone::Hand);
    let subjects = ["Forest", "Bear Cub", "Hill Giant"]
        .map(|name| put(&mut game, p.other(), name, Zone::Hand));
    let victim = Target::Player(p.other());
    for cleaved in [false, true] {
        let mut branch = game.clone();
        let action = if cleaved {
            cleave(fugue, PaidCastOrigin::Ordinary)
        } else {
            Action::AnnounceCast { card: fugue }
        };
        act(&mut branch, action);
        act(&mut branch, Action::ChooseTarget { target: victim });
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        act(&mut branch, Action::Pass);
        act(&mut branch, Action::Pass);
        assert_eq!(branch.actor(), Some(p));
        let choices = branch.legal_actions();
        for (index, card) in subjects.into_iter().enumerate() {
            let object = branch.object_ref(card);
            assert!(branch.observe(p).known_hand.contains(&object));
            let expected = index == 1 || (cleaved && index == 2);
            assert_eq!(
                choices.contains(&Action::ChooseRevealedDiscard { object }),
                expected
            );
            if !expected {
                reject(&mut branch, Action::ChooseRevealedDiscard { object });
            }
        }
        let card = subjects[if cleaved { 2 } else { 1 }];
        let object = branch.object_ref(card);
        act(&mut branch, Action::ChooseRevealedDiscard { object });
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
    }
    game.move_object(subjects[1], Zone::Library);
    cast(&mut game, fugue, Some(victim));
    settle(&mut game);
    assert_eq!(game.object_view(subjects[2]).zone, Zone::Hand);
    assert!(
        game.observe(p)
            .known_hand
            .contains(&game.object_ref(subjects[2]))
    );
}
