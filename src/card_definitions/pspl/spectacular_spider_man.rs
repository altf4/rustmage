// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLASH,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
