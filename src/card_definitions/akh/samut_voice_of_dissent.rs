// Direct typed rules from the pinned Oracle and XMage sources.
const GRANT: KeywordGrant = KeywordGrant::matching(CreatureFilter::OTHER_YOURS, Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH
        .union(Keywords::DOUBLE_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(GRANT)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::Untap(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
