// Direct typed behavior from the paired Oracle and pinned XMage sources.
const LOOK: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(5),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
))];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 1 }, LOOK),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, LOOK),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::AnimatePermanentGroup {
                filters: &[BattlefieldFilter {
                    kinds: ARTIFACT_KIND,
                    ..BattlefieldFilter::YOURS
                }],
                spec: AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: Some((5, 5)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
