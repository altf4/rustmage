// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::SKULK,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[
                Instruction::may_if(OptionalCondition::CanDraw, 2),
                Instruction::draw(1),
                Instruction::discard(1),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedKinds {
                relation: CastRelation::You,
                kinds: CREATURE_KIND,
            },
            &[
                Instruction::may_pay_generic::<2>(1),
                Instruction::create_tokens(Card::from_catalogue_id(15992), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
