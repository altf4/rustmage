// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::draw(1),
        Instruction::discard(1),
    ])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                exile_self: true,
                ..ActivationCost::mana(generic(5))
            },
            &[Instruction::affect_group(
                BattlefieldGroup::CREATURES,
                BattlefieldGroupEffect::Destroy,
            )],
        )
    }],
    ..CardRules::EMPTY
};
