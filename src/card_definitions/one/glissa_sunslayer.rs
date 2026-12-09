pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "You draw a card and lose 1 life.",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Draw(PlayerSet::Controller, 1),
                    Instruction::LoseLife(PlayerSet::Controller, 1),
                ],
            },
            SpellMode {
                text: "Destroy target enchantment.",
                targets: one(object(32)),
                program: &[Instruction::Destroy],
            },
            SpellMode {
                text: "Remove up to three counters from target permanent.",
                targets: one(object(0)),
                program: &[Instruction::RemoveUpToTargetCounters(3)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
