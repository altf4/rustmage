// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::surveil(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::CopyNextInstantSorcery { ability: 3 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::CopyNextInstantSorcery { ability: 4 }],
        ),
        TriggeredAbility::DELAYED_SPELL_COPY,
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::copy_spell(SpellCopyCount::Fixed(2))],
        ),
    ],
    ..CardRules::EMPTY
};
