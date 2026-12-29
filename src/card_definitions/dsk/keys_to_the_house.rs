use crate::engine::{RoomOperation, RoomSelection};

const SEARCH: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost::mana_and_tap(generic(1)).with_self_sacrifice(),
    &[Instruction::search(SearchSpec::reveal_to_hand(
        SearchFilter::BasicLand,
        1,
    ))],
);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        SEARCH,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                ..SEARCH.cost
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Subtype("Room"),
            }),
            program: &[Instruction::ChooseRoomDoor {
                selection: RoomSelection::Target,
                operation: RoomOperation::Either,
            }],
            sorcery: true,
            ..SEARCH
        },
    ],
    ..CardRules::EMPTY
};
