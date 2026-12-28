// Direct typed behavior from the paired Oracle and pinned XMage sources.
const LOOK: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(5),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Kinds(16),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
))];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: LOOK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    kinds: 16,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((5, 5)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        },
    ],
    ..CardRules::EMPTY
};
