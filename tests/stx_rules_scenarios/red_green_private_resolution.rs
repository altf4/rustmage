//! Private look/search groups, selected alternatives, and exact opponent-library cast permissions.
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FOREIGN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Opponent,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultAnyColorCastTo(PlayerSet::Controller),
        ],
    ),
    ..CardRules::EMPTY
};
const COLORLESS: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [0, 0, 0, 0, 0, 1],
            generic: 2,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToHandRememberCount(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 5,
                    count: LibrarySelectionCount::Fixed(5),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(5),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::LoseLifeScaled(
                PlayerSet::Controller,
                AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 3,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
const ALTERNATIVE: ManaCost = ManaCost {
    colored: [0, 0, 0, 2, 0, 0],
    generic: 2,
};
const MASTERY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            Instruction::DiscardThenDraw {
                players: PlayerSet::Opponent,
                count: DiscardCount::UpTo(AmountValue::Stat(StatValue::OpponentHandSize)),
                bonus: 0,
            },
            Instruction::search(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
            Instruction::DiscardRandom(PlayerSet::Controller, 3),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn opponent_library_grants_disallow_lands_and_preserve_required_colorless_mana() {
    let other = Card::from_name("Spellgyre").unwrap();
    let _scope = fixture_rules::activate(&[(Card::Divination, &FOREIGN), (other, &COLORLESS)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let foreign = spawn(&mut g, p.other(), other, Zone::Library);
    let land = put(&mut g, p.other(), "Forest", Zone::Library);
    for _ in 0..2 {
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
    }
    for viewer in [p, p.other()] {
        let observed = g.observe(viewer);
        for object in [g.object_ref(land), g.object_ref(foreign)] {
            let permission = observed
                .exile_permissions
                .iter()
                .find(|r| r.object == object)
                .unwrap();
            assert_eq!(permission.player, p);
            assert!(
                permission.cast_only && permission.spend_any_color && !permission.spend_any_mana
            );
        }
    }
    reject(&mut g, Action::PlayLand { card: land });
    g.state.players[p.index()].mana = [3, 0, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceExile { card: foreign });
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceExile { card: foreign });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
}

#[test]
fn private_top_five_choice_moves_the_remainder_and_loses_life_for_actual_hand_moves() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &LOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let cards: Vec<_> = ["Hill Giant", "Mountain", "Island", "Goblin Piker", "Murder"]
        .iter()
        .map(|name| put(&mut g, p, name, Zone::Library))
        .collect();
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(
        g.observe(p.other())
            .library_selection
            .is_none_or(|v| v.candidates.is_empty() && v.remaining.is_empty())
    );
    let old = g.snapshot();
    for count in [0, 2, 5] {
        let mut branch = g.clone();
        for &card in &cards[..count] {
            act(&mut branch, Action::SelectLibrary { card });
        }
        if branch
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut branch, Action::FinishLibrarySelection);
        }
        settle(&mut branch);
        for (i, &card) in cards.iter().enumerate() {
            assert_eq!(
                branch.object_view(card).zone,
                if i < count {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
        assert_eq!(branch.state.players[p.index()].life, 20 - 3 * count as i128);
        assert!(branch.observe(p.other()).known_hand.is_empty());
    }
    assert_eq!(g.snapshot(), old);
}

#[test]
fn selected_mastery_lets_the_opponent_discard_first_then_privately_search_and_discard_three() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &MASTERY)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    let held = put(&mut g, p, "Hill Giant", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Hand);
    let searched: Vec<_> = ["Island", "Mountain", "Plains"]
        .iter()
        .map(|name| put(&mut g, p, name, Zone::Library))
        .collect();
    let mut ordinary = g.clone();
    cast(&mut ordinary, spell, None);
    act(&mut ordinary, Action::Pass);
    act(&mut ordinary, Action::Pass);
    assert_eq!(ordinary.actor(), Some(p));
    act(&mut ordinary, Action::FinishSearch);
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(enemy).zone, Zone::Hand);
    let route = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(spell),
        face: CastFace::Normal,
        cost: ALTERNATIVE,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    act(&mut g, route);
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(p.other()));
    assert!(!g.observe(p).objects.iter().any(|o| o.id == enemy));
    act(&mut g, Action::Discard { card: enemy });
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 1);
    for &card in &searched[..2] {
        act(&mut g, Action::ChooseSearch { card });
    }
    let saved = g.snapshot();
    let mut copy = g.clone();
    for branch in [&mut g, &mut copy] {
        act(branch, Action::ChooseSearch { card: searched[2] });
        if branch.legal_actions().contains(&Action::FinishSearch) {
            act(branch, Action::FinishSearch);
        }
        settle(branch);
        assert_eq!(
            searched
                .iter()
                .copied()
                .chain([held])
                .filter(|&id| branch.object_view(id).zone == Zone::Graveyard)
                .count(),
            3
        );
    }
    assert_eq!(g.snapshot(), copy.snapshot());
    g.restore(&saved).unwrap();
}

#[test]
fn selected_alternative_draws_before_exile_only_if_a_target_survives() {
    const COST: ManaCost = ManaCost {
        colored: [0, 0, 1, 0, 0, 0],
        generic: 1,
    };
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[
                Instruction::IfPrintedManaAlternative {
                    cost: COST,
                    paid: true,
                    skip: 1,
                },
                Instruction::Draw(PlayerSet::Opponent, 1),
                Instruction::Exile,
            ],
        ),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(COST)],
        }],
        ..CardRules::EMPTY
    };
    let p = Player::P0;
    let _scope = fixture_rules::activate(&[(Card::Divination, &SPELL)]);
    let mut game = scenario(p);
    let card = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let target = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let mut ordinary = game.clone();
    cast(&mut ordinary, card, Some(Target::Card(target)));
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(target).zone, Zone::Exile);
    assert_eq!(
        ordinary.state.players[p.other().index()].cards_drawn_this_turn,
        0
    );
    let cast = Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        cost: COST,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    act(&mut game, cast);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(target, Zone::Hand);
    settle(&mut stale);
    assert_eq!(
        stale.state.players[p.other().index()].cards_drawn_this_turn,
        0
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(
        game.state.players[p.other().index()].cards_drawn_this_turn,
        1
    );
}
