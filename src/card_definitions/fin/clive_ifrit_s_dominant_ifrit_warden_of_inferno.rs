pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_if(OptionalCondition::CanDraw, 2),
        Instruction::discard_hand(PlayerSet::Controller),
        Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::Red)),
        ),
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Red; 2]))
            },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
