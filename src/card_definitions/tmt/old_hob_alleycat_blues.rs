// Direct typed behavior from full Oracle and complete pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Token,
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::CreateHastyTokensDestroyedAtEnd {
            token: Card(5245),
            amount: AmountValue::Fixed(1),
        }],
    )],
    ..CardRules::EMPTY
};
