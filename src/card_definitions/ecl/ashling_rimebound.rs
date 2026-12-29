// Both triggering events use the same printed mana effect, a regular stack ability.
const MANA: &[Instruction] = &[Instruction::AddMana(ManaProduction::Tagged {
    production: &ManaProduction::any_color(2),
    quality: &ManaQuality::restricted(ManaRestriction::SpellManaValueAtLeast(4)),
})];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    deck_limit: None,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfTransforms, MANA),
        TriggeredAbility::untargeted(TriggerCondition::YOUR_FIRST_MAIN, MANA),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Red],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
