// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtDamageToCreature {
            any_subtype: &["Spider"],
        },
        &[Instruction::destroy_permanent(Subject::Event)],
    )],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(6))
            },
            &[Instruction::create_tapped_tokens(Card(5262), 2)],
        )
    }],
    ..CardRules::EMPTY
};
