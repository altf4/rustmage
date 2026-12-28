//! A targeted resolving effect samples the current battlefield's controlled land counts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const CREATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::DrakeToken,
            amount: AmountValue::ControllerLandSurplusOverTarget,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const CHANGE_CONTROL: CardRules = CardRules {
    effect: Effect::Spell(one(object(2)), &[Instruction::GainControlUntilEndTurn]),
    ..CardRules::EMPTY
};
fn tokens(g: &Game, p: Player) -> usize {
    g.observe(p)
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
fn the_opponents_land_deficit_clamps_at_zero_and_creates_the_exact_positive_count() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CREATE)]);
    for (ours, theirs, expected) in [(0, 0, 0), (1, 3, 0), (2, 2, 0), (4, 1, 3)] {
        let p = Player::P1;
        let q = p.other();
        let mut g = scenario(p);
        for _ in 0..ours {
            put(&mut g, p, "Forest", Zone::Battlefield);
        }
        for _ in 0..theirs {
            put(&mut g, q, "Forest", Zone::Battlefield);
        }
        put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(q),
            },
        );
        pay(&mut g);
        let mut protected = g.clone();
        if protected.actor() != Some(q) {
            act(&mut protected, Action::Pass);
        }
        let ward = put(&mut protected, q, "Surge of Salvation", Zone::Hand);
        cast(&mut protected, ward, None);
        settle(&mut protected);
        assert_eq!(tokens(&protected, p), 0);
        assert_eq!(protected.object_view(spell).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(tokens(&g, p), expected);
        assert_eq!(tokens(&g, q), 0);
    }
}
#[test]
fn control_changing_after_announcement_changes_both_counts_on_the_owned_resolution_branch() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &CREATE), (Card::Shock, &CHANGE_CONTROL)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    for owner in [p, p, q] {
        put(&mut g, owner, "Plains", Zone::Battlefield);
    }
    let island = put(&mut g, q, "Island", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(q)));
    let response = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let saved = g.snapshot();
    let mut tied = g.clone();
    settle(&mut tied);
    assert_eq!(tokens(&tied, p), 0);
    let target = Target::Card(island);
    let action = Action::AnnounceCast { card: response };
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    tied.restore(&saved).unwrap();
    tied.apply_index(p, tied.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), tied.snapshot());
    act(&mut g, Action::ChooseTarget { target });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(island).controller, p);
    assert_eq!(tokens(&g, p), 2);
}
