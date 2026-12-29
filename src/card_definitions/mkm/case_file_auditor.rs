// Direct typed behavior from the pinned Oracle and XMage sources.
const AUDIT: &[Instruction] = &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
    LibraryLook::Fixed(6),
    LibrarySelectionSpec {
        count: LibrarySelectionCount::Fixed(1),
        filter: LibrarySelectionFilter::Kinds(ENCHANTMENT_KIND),
        optional: true,
        reveal: true,
        remainder: LibraryRemainder::BottomRandom,
    },
))];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: AUDIT,
        },
        TriggeredAbility {
            condition: TriggerCondition::CaseSolved(CastRelation::You),
            targets: TargetPlan::NONE,
            program: AUDIT,
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpendAnyColorForSpellSubtype("Case")],
    }],
    ..CardRules::EMPTY
};
