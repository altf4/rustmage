use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RECLUSE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::OtherThanEventObject {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                excluded: None,
            },
            min: 0,
            max: 1,
        }),
        program: &[Instruction::BottomLibrary],
    }],
    ..CardRules::EMPTY
};

#[test]
fn another_graveyard_card_excludes_this_death_result_and_allows_either_graveyard() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RECLUSE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let dying = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let cards =
        [player, player.other()].map(|owner| put(&mut game, owner, "Island", Zone::Graveyard));
    game.move_object(dying, Zone::Graveyard);
    game.prepare_triggers();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(dying),
        },
    );
    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    for card in cards {
        let mut branch = game.clone();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Library);
        let owner = branch.object_view(card).owner;
        assert_eq!(
            branch.state.players[owner.index()].library.first(),
            Some(&card)
        );
        assert_eq!(branch.object_view(dying).zone, Zone::Graveyard);
    }
}
