//! A targeting spell can trigger a discard payment even without ward.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SPELL_ONLY: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: true,
        },
        &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
    )],
    ..CardRules::EMPTY
};

#[test]
fn discard_trigger_tracks_just_the_opposing_targeting_spell() {
    let card = Card::from_name("Hill Giant").unwrap();
    let _scope = fixture_rules::activate(&[(card, &SPELL_ONLY)]);
    for caster in [Player::P0, Player::P1] {
        let mut game = scenario(caster);
        let giant = spawn(&mut game, caster.other(), card, Zone::Battlefield);
        let mine = spawn(&mut game, caster, card, Zone::Battlefield);
        let own = put(&mut game, caster, "Shock", Zone::Hand);
        cast(&mut game, own, Some(Target::Card(mine)));
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.object_view(mine).damage, 2);

        let discard = put(&mut game, caster, "Forest", Zone::Hand);
        let other = put(&mut game, caster.other(), "Island", Zone::Hand);
        let spell = put(&mut game, caster, "Murder", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(giant)));
        let [victim, trigger] = game.state.stack.as_slice() else {
            panic!("one spell and one trigger");
        };
        assert_eq!(
            trigger.related_stack.map(|s| (s.id, s.controller)),
            Some((victim.id, caster))
        );
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(caster));
        assert!(
            !game
                .observe(caster.other())
                .objects
                .iter()
                .any(|o| o.id == discard)
        );
        reject(&mut game, Action::Discard { card: other });
        let checkpoint = game.snapshot();
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        settle(&mut declined);
        assert_eq!(declined.object_view(giant).zone, Zone::Battlefield);
        assert_eq!(declined.object_view(discard).zone, Zone::Hand);
        assert_eq!(declined.object_view(spell).zone, Zone::Graveyard);

        let pay = Action::Discard { card: discard };
        let index = game.legal_actions().iter().position(|a| *a == pay).unwrap();
        let mut fork = game.clone();
        fork.apply_index(caster, game.revision(), index).unwrap();
        act(&mut game, pay);
        assert_eq!(game.snapshot(), fork.snapshot());
        settle(&mut game);
        assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        assert_eq!(game.object_view(other).zone, Zone::Hand);
        game.restore(&checkpoint).unwrap();
        assert_eq!(game.snapshot(), checkpoint);
    }
}
