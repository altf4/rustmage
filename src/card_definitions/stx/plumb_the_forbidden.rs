pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(1), Instruction::lose_life(1)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastAfterRangedSacrifice,
        targets: TargetPlan::NONE,
        program: &[Instruction::copy_spell(SpellCopyCount::RangedSacrifices)],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeRange { minimum: 0 },
            filter: SacrificeFilter::CREATURE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
