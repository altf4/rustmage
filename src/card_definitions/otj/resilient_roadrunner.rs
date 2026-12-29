// Complete typed behavior from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromSubtype("Coyote")],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::ONLY_HASTE_BLOCKERS,
        }],
    )],
    ..CardRules::EMPTY
};
