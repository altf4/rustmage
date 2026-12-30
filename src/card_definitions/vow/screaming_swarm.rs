pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::attack_with(1, AttackerFilter::Any),
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::Amount(AmountValue::DeclaredAttackerCount),
        )],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
            &[Instruction::PutSourceInLibrary {
                origin: crate::engine::Zone::Graveyard,
                position: LibraryPosition::FromTop(2),
            }],
        )
    }],
    ..CardRules::EMPTY
};
