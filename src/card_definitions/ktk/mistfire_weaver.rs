pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(2, &[ChoiceColor::Blue]),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HEXPROOF,
        }],
    }],
    ..CardRules::EMPTY
};
