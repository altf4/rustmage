pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: PERMANENT_KINDS,
            relation: TargetRelation::DamagedPlayer,
            nonland: true,
            ..ObjectTarget::GRAVEYARD
        })),
        program: &[Instruction::CastTargetedGraveyardPaid {
            spend_any_mana: true,
            exile_on_graveyard: false,
        }],
    }],
    ..CardRules::EMPTY
};
