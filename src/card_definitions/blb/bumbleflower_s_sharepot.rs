pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(5)).with_self_sacrifice(),
            one(TargetRule::NONLAND_PERMANENT),
            &[Instruction::DESTROY],
        )
    }],
    ..CardRules::EMPTY
};
