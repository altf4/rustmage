//! A nontargeted optional choice on either side precedes a simultaneous power-based sweep.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GROW_AND_DESTROY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberAnyPermanents,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    kinds: 1,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(2),
            },
            Instruction::PutRememberedPermanentCounters {
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::GrantRememberedCreatures(Keywords::LIFELINK),
            Instruction::DestroyCreaturesWithPowerAtMost(2),
        ],
    ),
    ..CardRules::EMPTY
};
const HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};

#[test]
fn can_save_either_players_creature_without_targeting_or_decline_before_the_sweep() {
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &GROW_AND_DESTROY),
        (Card::GrizzlyBears, &HEXPROOF),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let protected = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let mine = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let larger = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let wrong = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let invalid = Action::ChooseEffectObject {
        object: game.object_ref(wrong),
    };
    reject(&mut game, invalid);
    for recipient in [Some(protected), Some(mine), None] {
        let mut branch = game.clone();
        let action = recipient.map_or(Action::ChooseOptional { accept: false }, |id| {
            Action::ChooseEffectObject {
                object: branch.object_ref(id),
            }
        });
        let before = branch.snapshot();
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = branch.clone();
        indexed
            .apply_index(player, branch.revision(), index)
            .unwrap();
        act(&mut branch, action);
        assert_eq!(indexed.snapshot(), branch.snapshot());
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.snapshot(), before);
        settle(&mut branch);
        for id in [mine, protected] {
            if Some(id) == recipient {
                assert_eq!(stats(&branch, id), (4, 4));
                assert!(branch.keywords(id).contains(Keywords::LIFELINK));
                assert_eq!(branch.state.objects[id as usize].targeted_this_turn_by, 0);
            } else {
                assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
            }
        }
        for survivor in [larger, wrong] {
            assert_eq!(branch.object_view(survivor).zone, Zone::Battlefield);
        }
    }
}
