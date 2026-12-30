// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::VIGILANCE,
            },
            Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                power: 1,
                toughness: 1,
            },
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card::from_catalogue_id(3198)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
