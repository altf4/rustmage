const COLORS: Mana = [1, 1, 1, 1, 1, 0];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControllerCannotCastPermanentSpells],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    static_groups: GROUPS,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(4))
        },
        &[
            Instruction::AddMana(ManaProduction::Fixed(COLORS)),
            Instruction::CopyNextSpell { ability: 0 },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedSpellCastAny,
        &[Instruction::ExileUntilLesserInstantSorceryCastFreeThisTurn],
    )],
    ..CardRules::EMPTY
};
