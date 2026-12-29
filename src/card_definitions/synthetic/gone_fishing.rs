// The instant Adventure on Lake-town Mariners, using the established batch blink.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::exactly(2, TargetRule::your_permanent(CREATURE_KIND | LAND_KIND)),
        &[Instruction::BlinkImmediately {
            counter: None,
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2439)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
