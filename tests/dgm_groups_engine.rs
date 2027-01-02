//! Fixed recipients and actual zone arrivals for group effects.
use crate::{flows::tokens, forks::branch, passes, support::*};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const BIRD: Card = Card::from_catalogue_id(5237);

fn rules() -> fixture_rules::Guard {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::PLAYER),
            &[
                Instruction::ExileGraveyardKindsRememberCount {
                    players: PlayerSet::Targeted,
                    kinds: CREATURE_KIND,
                },
                Instruction::GainLife(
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
    const LOCK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DetainOpposingNonlands {
                maximum_mana_value: 4,
            }],
        ),
        ..CardRules::EMPTY
    };
    const POPULATE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::CHOOSE_CREATURE_TOKEN,
                Instruction::CreateCopyOfRememberedPermanent,
            ],
        ),
        ..CardRules::EMPTY
    };
    const MAKE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::create_tokens(BIRD, 1),
                Instruction::CHOOSE_CREATURE_TOKEN,
                Instruction::CreateCopyOfRememberedPermanent,
            ],
        ),
        ..CardRules::EMPTY
    };
    fixture_rules::activate(&[
        (Card::Shock, &EXILE),
        (Card::from_name("Opt").unwrap(), &LOCK),
        (Card::Divination, &POPULATE),
        (Card::from_name("Lightning Strike").unwrap(), &MAKE),
    ])
}

#[test]
fn graveyard_kind_filter_counts_only_the_target_players_exiled_creature_cards() {
    let _rules = rules();
    for target in [P, Q] {
        let mut g = scenario(P);
        let bear = put(&mut g, target, "Bear Cub", Graveyard);
        let artifact = put(&mut g, target, "Bronze Sable", Graveyard);
        let land = put(&mut g, target, "Forest", Graveyard);
        let other = put(&mut g, target.other(), "Wind Drake", Graveyard);
        for _ in 0..2 {
            let spell = put(&mut g, P, "Shock", Hand);
            cast(&mut g, spell, Some(Target::Player(target)));
            if target == Q {
                let mut lost = g.clone();
                put(&mut lost, Q, "Leyline of Sanctity", Battlefield);
                settle(&mut lost);
                assert_eq!(lost.state.players[0].life, g.state.players[0].life);
                assert_eq!(lost.object_ref(bear), g.object_ref(bear));
            }
            settle(&mut g);
            assert_eq!(g.state.players[0].life, 26);
            for id in [bear, artifact] {
                assert_eq!(g.object_view(id).zone, Exile);
            }
            for id in [land, other] {
                assert_eq!(g.object_view(id).zone, Graveyard);
            }
        }
    }
}

#[test]
fn populate_copies_the_token_created_earlier_in_the_same_resolution() {
    let _rules = rules();
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let no_tokens = put(&mut g, P, "Divination", Hand);
    cast(&mut g, no_tokens, None);
    settle(&mut g);
    assert_eq!(tokens(&g, P, Card::from_name("Bear Cub").unwrap()), [bear]);
    let spell = put(&mut g, P, "Lightning Strike", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
    let bird = tokens(&g, P, BIRD)[0];
    let pick = |g: &Game, card| Action::ChooseEffectObject {
        object: g.object_ref(card),
    };
    let wrong = pick(&g, bear);
    reject(&mut g, wrong);
    let choice = pick(&g, bird);
    branch(&mut g, choice);
    settle(&mut g);
    let original = tokens(&g, P, BIRD);
    assert_eq!(original.len(), 2);
    g.add_counter(bird, CounterKind::PlusOne, 2);
    g.state.objects[bird as usize].tapped = true;
    let other = *original.iter().find(|&&id| id != bird).unwrap();
    g.record_control(g.object_ref(other), Q, None);
    let spell = put(&mut g, P, "Divination", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    let enemy = pick(&g, other);
    reject(&mut g, enemy);
    let choice = pick(&g, bird);
    branch(&mut g, choice);
    settle(&mut g);
    let copied = tokens(&g, P, BIRD)
        .into_iter()
        .find(|id| !original.contains(id))
        .unwrap();
    assert_eq!(stats(&g, bird), (3, 3));
    assert_eq!(stats(&g, copied), (1, 1));
    assert!(!g.object_view(copied).tapped);
    assert!(g.object_view(copied).keywords.contains(Keywords::FLYING));
}

#[test]
fn detain_checks_live_nonlands_once_and_blocks_attack_manual_mana_and_funding_until_next_turn() {
    let _rules = rules();
    let mut g = scenario(Q);
    let elf = put(&mut g, Q, "Llanowar Elves", Battlefield);
    let piker = put(&mut g, Q, "Riot Piker", Battlefield);
    let big = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    let land = put(&mut g, Q, "Forest", Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Battlefield);
    let bear = put(&mut g, Q, "Grizzly Bears", Hand);
    g.state.players[1].mana = [0; 6];
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: bear })
    );
    let spell = put(&mut g, P, "Opt", Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Graveyard);
    let rows = g.source_linked_effect_views().unwrap();
    assert_eq!(rows.len(), 4);
    for card in [elf, piker] {
        assert_eq!(
            rows.iter()
                .filter(|row| row.recipient == g.object_ref(card))
                .count(),
            2
        );
    }
    assert!(
        rows.iter()
            .all(|row| row.controller == P && row.recipient.card != ally)
    );
    reject(&mut g, Action::TapMana { card: elf });
    reject(&mut g, Action::AnnounceCast { card: bear });
    assert!(g.legal_actions().contains(&Action::TapMana { card: land }));
    let late = put(&mut g, Q, "Llanowar Elves", Battlefield);
    assert!(g.legal_actions().contains(&Action::TapMana { card: late }));
    let mut blink = g.clone();
    blink.move_object(elf, Exile);
    blink.move_object(elf, Battlefield);
    blink.state.objects[elf as usize].summoning_sick = false;
    branch(&mut blink, Action::TapMana { card: elf });
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [elf, piker] {
        reject(&mut g, Action::Attack { card });
    }
    assert!(g.legal_actions().contains(&Action::Attack { card: big }));
    act(&mut g, Action::FinishAttackers);
    crate::flows::advance(&mut g, |g| {
        g.state.active == P && g.state.pending == Pending::Priority
    });
    act(&mut g, Action::Pass);
    branch(&mut g, Action::TapMana { card: elf });
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    crate::flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    assert_eq!(g.state.active, Q);
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: piker });
    act(&mut g, Action::FinishAttackers);
}
