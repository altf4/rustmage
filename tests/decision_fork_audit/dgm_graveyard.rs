//! Reconstruct the source and the grantor at each choice, including after a
//! hidden card becomes public during a mill payment.
use super::*;
#[path = "../support/dgm_graveyard_engine_fixtures.rs"]
mod rules;

const MILL_ONE: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 1)]);

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &MILL_ONE)
            .rules("Hill Giant", &rules::SKELETON)
            .top(&["Hill Giant", "Bear Cub"])
            .start(audit);
        t.resolve("Opt");
        let source = t.id("Hill Giant");
        t.announce_ability("Hill Giant", 0);
        t.act(Action::BeginOrderedCosts);
        let costs = t.game().observe(P0).cast_costs.unwrap();
        assert_eq!(costs.clauses.len(), 2);
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Mill(4))
            .unwrap() as u16;
        t.act(Action::ChooseCastCost { clause });
        let top = t.id("Bear Cub");
        assert_eq!(t.game().object_view(top).zone, Zone::Graveyard);
        assert_eq!(t.game().library_card_count(P0), 0);
        t.finish_payment();
        t.pass();
        assert!(t.game().on_battlefield(source));
    }
    {
        let mut t = Deal::new(&["Hill Giant", "Opt"])
            .rules("Opt", &MILL_ONE)
            .rules("Hill Giant", &rules::PROVIDER)
            .top(&["Dryad Militant"])
            .start(audit);
        t.resolve("Hill Giant");
        t.resolve("Opt");
        let source = t.game().object_ref(t.id("Dryad Militant"));
        let grantor = t.game().object_ref(t.id("Hill Giant"));
        t.act(Action::AnnounceGraveyardGrant {
            source,
            grantor,
            ability: 0,
        });
        t.first(K::ActivationCost);
        t.target_card("Hill Giant");
        t.pay();
        assert_eq!(t.game().object_view(source.card).zone, Zone::Exile);
        t.pass();
        assert_eq!(
            t.game().counter_count(grantor.card, CounterKind::PlusOne),
            2
        );
    }
    {
        const ATTACKER: CardRules = opener(2, 2);
        const MANA: CardRules = CardRules {
            activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
                ManaProduction::Fixed([0, 0, 0, 0, 0, 3]),
            )])],
            ..opener(1, 1)
        };
        let mut t = Deal::new(&["Hill Giant", "Bear Cub", "Bronze Sable"])
            .rules("Hill Giant", &rules::SHAMAN)
            .rules("Bear Cub", &ATTACKER)
            .rules("Bronze Sable", &MANA)
            .begin(audit);
        t.open();
        t.until(K::Attackers);
        let card = t.id("Bear Cub");
        t.act(Action::Attack { card });
        t.act(Action::FinishAttackers);
        t.mana();
        t.announce_ability("Hill Giant", 0);
        t.target_card("Bear Cub");
        t.pay();
        t.pass();
        t.until(K::Blockers);
        t.act(Action::FinishBlockers);
        t.pass();
        assert_eq!(t.game().state.step, Step::CombatDamage);
        let mana = t.id("Bronze Sable");
        t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == mana));
        t.pass();
        assert_eq!(t.kind(), K::ResolutionMana);
        t.act(Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        });
        assert_eq!(t.game().object_view(t.id("Hill Giant")).zone, Zone::Hand);
    }
}
