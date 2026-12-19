use super::*;
use Instruction::*;

const RETURN: CardRules = spell(&[
    Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
    ReturnOwnedGraveyardPermanentsOfKinds(1 | 32),
]);

pub(super) fn exercise(audit: &mut Audit) {
    {
        const COPY: CardRules = CardRules {
            triggers: &[TriggeredAbility {
                condition: TriggerCondition::CreaturesFromGraveyardEnterYou { other: true },
                targets: TargetPlan::NONE,
                program: &[CopyEntryBatchCreature],
            }],
            ..opener(2, 4)
        };
        let mut t = Deal::new(&["Opt", "Grizzly Bears"])
            .rules("Opt", &RETURN)
            .rules("Grizzly Bears", &COPY)
            .top(&["Wilt-Leaf Liege", "Wilt-Leaf Liege"])
            .start(audit);
        t.resolve("Opt");
        t.first(K::EntryTimestamp);
        t.pass();
        t.first(K::EntryBatchCopy);
    }
    {
        let mut t = Deal::new(&["Opt", "Containment Priest"])
            .top(&["Famished Worldsire", "Bear Cub"])
            .rules("Opt", &RETURN)
            .start(audit);
        t.land("Forest");
        t.resolve("Containment Priest");
        t.resolve("Opt");
        let devour = t.id("Famished Worldsire");
        t.pick(
            |a| matches!(a, Action::ChooseEntryReplacementEntrant { object } if object.card == devour),
        );
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseEntryReplacement {
                    intrinsic: true,
                    ..
                }
            )
        });
        t.pick(|a| matches!(a, Action::ChooseEntryDevour { .. }));
        if t.kind() == K::EntryDevour {
            t.act(Action::FinishEntryDevour);
        }
    }
    {
        let mut t = Deal::new(&["Opt", "Bear Cub"])
            .top(&["Pacifism", "Forest"])
            .rules("Opt", &RETURN)
            .start(audit);
        t.resolve("Bear Cub");
        t.resolve("Opt");
        t.first(K::AuraEntry);
    }
}
