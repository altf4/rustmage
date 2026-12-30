//! Shared rules used by the benchmark cards.
use crate::flows::{advance, announce_activation, apply_raw_and_index, choose_targets};
use crate::keywords::triggered;
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn reveal_until_land_stops_at_the_first_land() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[Instruction::RevealUntilLandToGraveyard(PlayerSet::Targeted)],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RULES)]);
    for player in [P, Q] {
        let mut g = scenario(P);
        let bottom = put(&mut g, player, "Island", Zone::Library);
        let land = put(&mut g, player, "Forest", Zone::Library);
        let top = put(&mut g, player, "Shock", Zone::Library);
        let card = put(&mut g, P, "Opt", Zone::Hand);
        cast(&mut g, card, Some(Target::Player(player)));
        triggered(&mut g, &[]);
        for viewer in [P, Q] {
            let view = g.observe(viewer);
            assert_eq!(
                view.zone_reveals
                    .iter()
                    .map(|v| (v.card, v.owner, v.from))
                    .collect::<Vec<_>>(),
                [top, land].map(|id| (g.object_view(id).card, player, Zone::Library))
            );
        }
        assert_eq!(g.object_view(bottom).zone, Zone::Library);
        assert_eq!(g.object_view(land).zone, Zone::Graveyard);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    }
}

#[test]
fn sacrificed_blocker_remembers_only_its_attacker() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(0, 3),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::RED).with_self_sacrifice(),
            TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::BlockedBySource,
            })),
            &[Instruction::damage(2)],
        )],
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Whip Vine").unwrap(), &RULES)]);
    let mut g = scenario(Q);
    let blocker = put(&mut g, P, "Whip Vine", Zone::Battlefield);
    let attacker = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [attacker, other] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    act(&mut g, Action::Pass);
    g.state.players[P.index()].mana = [0, 0, 0, 1, 0, 0];
    announce_activation(&mut g, blocker, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    apply_raw_and_index(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    choose_targets(&mut g, &[]);
    pay(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}

#[test]
fn one_subtype_count_serves_the_entire_stack_target_menu() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(
                TargetRule::SpellManaValueAtMostControlledSubtype("Rat"),
            )),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Counterspell").unwrap(), &RULES)]);
    for width in [4, 48] {
        let mut g = scenario(Q);
        let counter = put(&mut g, P, "Counterspell", Zone::Hand);
        let mut stack = Vec::new();
        for _ in 0..width {
            let spell = put(&mut g, Q, "Shock", Zone::Hand);
            g.state.players[1].mana[3] = 1;
            cast(&mut g, spell, Some(Target::Player(P)));
            stack.push(spell);
        }
        for _ in 0..2 * width {
            put(&mut g, Q, "Ravenous Rats", Zone::Battlefield);
        }
        act(&mut g, Action::Pass);
        reject(&mut g, Action::AnnounceCast { card: counter });
        put(&mut g, P, "Ravenous Rats", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: counter });
        Game::take_controlled_rat_count_rows();
        let menu = g.legal_actions();
        let rows = Game::take_controlled_rat_count_rows();
        assert_eq!(rows, g.state.objects.len(), "{width} spells");
        for card in stack {
            assert!(menu.contains(&Action::ChooseTarget {
                target: Target::Spell(card)
            }));
        }
    }
}

#[test]
fn resolution_type_is_chosen_before_any_library_information() {
    const LAND: CardTypeChoice = CardTypeChoice::Noncreature(NoncreatureCardType::Land);
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseCardTypeFrom(&[CardTypeChoice::Creature, LAND]),
                Instruction::RevealTopToHandOthersToGraveyard {
                    amount: 4,
                    filter: LibrarySelectionFilter::ResolutionChosenCardType,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &RULES)]);
    let mut g = scenario(P);
    let below = put(&mut g, P, "Island", Zone::Library);
    let group =
        ["Grizzly Bears", "Forest", "Shock", "Bear Cub"].map(|n| put(&mut g, P, n, Zone::Library));
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCardType { .. })
    });
    for player in [P, Q] {
        assert!(g.observe(player).zone_reveals.is_empty());
    }
    assert_eq!(
        g.legal_actions(),
        [
            Action::Concede,
            Action::ChooseResolutionCardType {
                card_type: CardTypeChoice::Creature
            },
            Action::ChooseResolutionCardType { card_type: LAND },
        ]
    );
    reject(
        &mut g,
        Action::ChooseResolutionCardType {
            card_type: CardTypeChoice::Noncreature(NoncreatureCardType::Instant),
        },
    );
    for card_type in [LAND, CardTypeChoice::Creature] {
        let mut b = g.clone();
        apply_raw_and_index(&mut b, Action::ChooseResolutionCardType { card_type });
        settle(&mut b);
        for player in [P, Q] {
            assert_eq!(
                b.observe(player)
                    .zone_reveals
                    .iter()
                    .map(|row| row.card)
                    .collect::<Vec<_>>(),
                group
                    .iter()
                    .rev()
                    .map(|&id| b.object_view(id).card)
                    .collect::<Vec<_>>()
            );
        }
        for (i, id) in group.into_iter().enumerate() {
            let picked = if card_type == LAND {
                i == 1
            } else {
                i == 0 || i == 3
            };
            assert_eq!(
                b.object_view(id).zone,
                if picked { Zone::Hand } else { Zone::Graveyard }
            );
        }
        assert_eq!(b.object_view(below).zone, Zone::Library);
    }
}
