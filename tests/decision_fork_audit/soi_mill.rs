//! Fork before the committed mill and again as the controller chooses the discard.
use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    const REMOVAL: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::battlefield(
            ActivationCost {
                life: 1,
                sacrifice: true,
                additional: Some(AdditionalCost::mill_and_discard(1)),
                ..ActivationCost::mana(ManaCost::BLACK)
            },
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::DESTROY],
        )],
        ..CardRules::EMPTY
    };
    let enchantment = "Omen of the Sea";
    let mut t = Deal::new(&[enchantment, "Grizzly Bears", "Shock", "Mountain"])
        .rules(enchantment, &REMOVAL)
        .top(&["Hill Giant"])
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve(enchantment);
    t.announce_ability(enchantment, 0);
    t.target_card("Grizzly Bears");
    t.act(Action::BeginOrderedCosts);
    for kind in [
        CastCostClause::Mill(1),
        CastCostClause::SacrificeSource,
        CastCostClause::Additional,
    ] {
        let clause = t
            .game()
            .observe(P0)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == kind && !row.paid)
            .unwrap() as u16;
        t.act(Action::ChooseCastCost { clause });
        assert_eq!(
            t.game().object_view(t.id("Hill Giant")).zone,
            Zone::Graveyard
        );
    }
    let object = t.game().object_ref(t.id("Shock"));
    assert!(
        t.game()
            .observe(P1)
            .objects
            .iter()
            .all(|o| o.id != object.card)
    );
    t.act(Action::ChooseAdditionalCost { object });
    t.finish_payment();
    t.pass();
    for name in [enchantment, "Shock", "Grizzly Bears"] {
        assert_eq!(t.game().object_view(t.id(name)).zone, Zone::Graveyard);
    }
}
